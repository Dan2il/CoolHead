mod handlers;
mod texts;
mod models;
mod storage;
mod infra;
mod domain;

use std::sync::Arc;

use teloxide::prelude::*;
use sqlx::postgres::PgPoolOptions;

use crate::handlers::handlers::plan_handler;
use crate::handlers::handlers::start_handler;
use crate::handlers::handlers::list_handler;
use crate::handlers::handlers::Repository;
use crate::storage::postgre::Postgres;
use crate::infra::redis_repo::RedisRepo;
use crate::texts::text;
use crate::domain::purchases_loop::start_reminder_loop;


#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    tracing_subscriber::fmt()
        .with_target(false)
        .init();

    let token = match dotenv::var("TELEGRAM_BOT_TOKEN") {
        Ok(t) => {
            tracing::info!("Read bot-token");
            t
        }
        Err(e) => {
            tracing::error!("Error read token: {:#?}", e);
            return;
        }
    };

    let db_url = match dotenv::var("DATABASE_URL") {
        Ok(d) => {
            tracing::info!("Read DB URL");
            d
        }
        Err(e) => {
            tracing::error!("Error read DB URL: {:#?}", e);
            return;
        }
    };

    let pool = match PgPoolOptions::new()
        .max_connections(50)
        .connect(&db_url)
        .await {
            Ok(p) => {
                tracing::info!("Create DB pool");
                p
            }
            Err(e) => {
                tracing::error!("Error create DB pool: {:#?}", e);
                return;
            }
        };
    let repo:Arc<dyn Repository + Send + Sync> = Arc::new(Postgres{
        pool: pool,
    });

    let redis_url = dotenv::var("REDIS_URL").expect("REDIS_URL must be set");
    let redis_client = redis::Client::open(redis_url).expect("Invalid Redis URL");
    let redis_repo = Arc::new(RedisRepo::new(redis_client));



    let bot = teloxide::prelude::Bot::new(token);
    tracing::info!("Create bot");

    let handler = Update::filter_message().endpoint({
        let repo = Arc::clone(&repo);
        move |bot: Bot, msg: Message| {
            let repo = Arc::clone(&repo);
            let red = Arc::clone(&redis_repo);
            async move {
                handle_message(bot, repo, red, msg).await
            }
        }
    });
    start_reminder_loop(bot.clone(), Arc::clone(&repo));
    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;

}

async fn handle_message(
    bot: Bot,
    repo: Arc<dyn Repository + Send + Sync>,
    redis: Arc<RedisRepo>,
    message: Message,
) -> Result<(), teloxide::RequestError> {
    if let Some(text) = message.text() {
        match text {
            "/start" => {
                start_handler(bot, &repo, message.chat.id.0).await.ok();
            }
            "О Боте" => {
                bot.send_message(message.chat.id, text::ABOUT_BOT)
                    .await?;
            }
            "Запланировать" => {
                match plan_handler(bot, &repo, redis, message).await {
                    Ok(_) => {
                        tracing::info!("plan_handler успешно завершён");
                    }
                    Err(e) => {
                        tracing::error!("Ошибка в plan_handler: {:?}", e);
                    }
                };
            }
            "Список" => {
                list_handler(bot, &repo, message).await.ok();
                // bot.send_message(message.chat.id, "Ваш список покупок пуст")
                    // .await?;
            }
            _ => {
                tracing::info!("Received text: {:?}", text);
                plan_handler(bot, &repo, redis, message).await.ok();
            }
        }
    }

    Ok(())
}