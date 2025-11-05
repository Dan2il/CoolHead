use redis::Msg;
use teloxide::prelude::*;
use teloxide::types::{KeyboardButton, KeyboardMarkup, InlineKeyboardButton};
use teloxide::prelude::Requester;
use tokio::task::Id;
use std::sync::Arc;
use sqlx::Row;
use teloxide::utils::markdown::escape;

use crate::text::START;
use crate::infra::redis_repo::RedisRepo;
use crate::domain::fsm::{BotAction, PlanState, Event};
use crate::models::models::{Purchase, PurchaseStatus};

#[async_trait::async_trait]
pub trait Repository: Send + Sync {
    async fn create_user(&self, user_id: String) -> anyhow::Result<()>;
    async fn add_purchase(&self, purchase: Purchase) -> anyhow::Result<()>;
    async fn get_user_id(&self, tg_id: &str) -> anyhow::Result<i64>;
    async fn get_list(&self, user_id: i64) -> anyhow::Result<Vec<sqlx::postgres::PgRow>>;
    async fn get_reminde_purchases(&self) -> anyhow::Result<Vec<sqlx::postgres::PgRow>>;
    async fn update_reminded_purchases(&self, purchases_id: i64) -> anyhow::Result<()>;
}


pub async fn start_handler(
    bot: Bot,
    repo: &Arc<dyn Repository + Send + Sync>,
    id: i64,
) -> Result<(), Box<dyn std::error::Error>> {
    tracing::info!("Process start_handler");
    let keyboard = KeyboardMarkup::new(vec![
        vec![KeyboardButton::new("О Боте")],
        vec![KeyboardButton::new("Запланировать")],
        vec![KeyboardButton::new("Список")],
    ]).resize_keyboard();

    // let keyboard = InlineKeyboardMarkup::new(vec![
    //     vec![InlineKeyboardButton::callback("О Боте", "about_bot")],
    //     vec![InlineKeyboardButton::callback("Запланировать", "plan")],
    //     vec![InlineKeyboardButton::callback("Cписок", "list")],
    // ]);


    bot.send_message(ChatId(id), START)
        .reply_markup(keyboard)
        .await?;
    
    repo.create_user(id.to_string()).await?;

    Ok(())
}

pub async fn list_handler(
    bot: Bot,
    repo: &Arc<dyn Repository + Send + Sync>,
    msg: Message,
) -> Result<(), Box<dyn std::error::Error>> {
    tracing::info!("list_handlers");
    let tg_id = msg.chat.id.0;
    tracing::info!("tg_id: {:#?}", tg_id);
    let user_id = repo.get_user_id(&tg_id.to_string()).await?;
    tracing::info!("user_id: {:#?}", user_id);
    let list = repo.get_list(user_id).await?;

    tracing::info!("{:#?}", list);

    let mut text = String::new();

    if list.is_empty() {
        text.push_str("Ваш список пуст");
    } else {
        text.push_str("*Список покупок:*\n\n");

        for row in list {
            let id: i64 = row.try_get("id").unwrap_or_default();
            let name: String = row.try_get("name").unwrap_or_default();

            let cost: String = row.try_get("cost").unwrap_or_default();

            let status: String = row.try_get("status").unwrap_or_default();
            let time: chrono::DateTime<chrono::Utc> =
                row.try_get("created_at").unwrap_or_else(|_| chrono::Utc::now());

            let time_str = time.format("%Y-%m-%d %H:%M").to_string();

            text.push_str(&format!(
                "• *{}* — {} ₽\n   _Статус_: {}\n   _Добавлено_: {}\n\n",
                escape(&name),
                escape(&cost.to_string()),
                escape(&status),
                escape(&time_str),
            ));
        }
    }

    bot.send_message(ChatId(tg_id), text)
        .parse_mode(teloxide::types::ParseMode::MarkdownV2)
        .await?;

    Ok(())   
}

pub async fn plan_handler(
    bot: Bot,
    repo: &Arc<dyn Repository + Send + Sync>,
    redis: Arc<RedisRepo>,
    msg: Message,
) -> Result<(), teloxide::RequestError> {
    let user_id = msg.chat.id.0;
    let text = msg.text().unwrap_or_default();

    let current_state = redis
        .get_state::<PlanState>(user_id)
        .await
        .unwrap_or_default()
        .unwrap_or(PlanState::Empty);
    tracing::info!("current_state: {:#?}", current_state);


    let event = match (&current_state, text) {
        (PlanState::Empty, "Запланировать") => Event::Start,
        (PlanState::WaitName, _) => Event::NameEntered(text.to_string()),
        (PlanState::WaitCost { .. }, _) => Event::CostEntered(text.to_string()),
        _ => return Ok(()),
    };

    let (next_state, action) = current_state.on_event(event);
    tracing::info!("next_state: {:#?}", next_state);

    redis.set_state(user_id, &next_state).await.ok();

    match action {
        BotAction::SendMessage(msg) => {
            bot.send_message(ChatId(user_id), msg).await?;
        }
        BotAction::Save { name, cost } => {
            let p = Purchase{
                user_id: user_id,
                id: 0,
                name: name.clone(),
                cost: cost.clone(),
                status: PurchaseStatus::Planned,
            };
            match repo.add_purchase(p).await {
                Ok(_) => {
                    tracing::info!("Add purchase in DB")
                }
                Err(e) => {
                    tracing::error!("Error add purchase in DB: {:#?}", e)
                }
            }
            bot.send_message(ChatId(user_id), format!("✅ Добавлено: {name} ({cost}₽)")).await?;
            redis.del_state(user_id).await.ok();
        }
        _ => {}
    }

    Ok(())
}