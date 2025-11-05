
use teloxide::prelude::*;
use std::sync::Arc;
use teloxide::types::{ChatId, ParseMode};
use tokio::time::{interval, Duration};
use tracing::error;
use sqlx::Row;

use crate::handlers::handlers::Repository;

pub async fn start_reminder_loop(bot: Bot, repo: Arc<dyn Repository + Send + Sync>) {
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(300)); // 5 минут
        loop {
            ticker.tick().await;

            if let Err(e) = send_reminders(bot.clone(), repo.clone()).await {
                error!("Ошибка при отправке напоминаний: {:?}", e);
            }
        }
    });
}

pub async fn send_reminders(
    bot: Bot, repo: Arc<dyn Repository + Send + Sync>,
) -> anyhow::Result<()> {

    let purchases = repo.get_reminde_purchases().await?;

    for row in purchases {
        let name: String = row.get("name");
        let cost: f64 = row.get("cost");
        let user_id: i64 = row.get("user_id");

        let msg = format!(
            "🕒 Прошло 3 дня с момента, как вы запланировали покупку:\n\n\
            💡 *{}* — {} ₽\n\n\
            Всё ещё хотите купить?",
            name, cost
        );

        if let Err(e) = bot
            .send_message(ChatId(user_id), msg)
            .parse_mode(ParseMode::MarkdownV2)
            .await
        {
            error!("Ошибка при отправке пользователю {}: {:?}", user_id, e);
            continue;
        }

        // repo.update_reminded_purchases(row.get("id")).await?;
    }
    Ok(())
}
