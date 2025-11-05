
use anyhow::Ok;
use sqlx::PgPool;
use sqlx::Row;

use crate::handlers::handlers::Repository;
use crate::models::models::Purchase;

pub struct Postgres {
    pub pool: PgPool,
}

impl Postgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}


#[async_trait::async_trait]
impl Repository for Postgres {
    async fn create_user(&self, user_id: String) -> anyhow::Result<()> {
        sqlx::query("
            INSERT INTO users (tg_id)
            VALUES ($1)
            ON CONFLICT (tg_id) DO NOTHING;
        ").bind(user_id).execute(&self.pool).await?;

        Ok(())
    }

    async fn get_user_id(&self, tg_id: &str) -> anyhow::Result<i64> {
        let rec = sqlx::query(
            "
            SELECT id FROM users WHERE tg_id = $1
            ",
        ).bind(tg_id)
        .fetch_optional(&self.pool)
        .await?;

        match rec {
            Some(r) => Ok(r.get("id")),
            None => anyhow::bail!("User not found"), // или возвращаем Option<i64>
        }
    }

    async fn add_purchase(
        &self,
        purchase: Purchase,
    ) -> anyhow::Result<()> {
        self.create_user(purchase.user_id.to_string()).await.ok();
        let user_id = self.get_user_id(&purchase.user_id.to_string()).await?;
        sqlx::query("
            insert into purchases
            (user_id, name, cost, status)
            values ($1, $2, $3, $4);
        ").bind(user_id)
        .bind(purchase.name)
        .bind(purchase.cost)
        .bind(purchase.status.to_string())
        .execute(&self.pool)
        .await?;
    
    Ok(())
    }

    async fn get_list(&self, user_id: i64) -> anyhow::Result<Vec<sqlx::postgres::PgRow>> {
    let rows = sqlx::query("
        SELECT *
        FROM purchases
        WHERE user_id = $1
    ")
    .bind(user_id)
    .fetch_all(&self.pool)
    .await?;

    Ok(rows)
    }

    async fn get_reminde_purchases(&self) -> anyhow::Result<Vec<sqlx::postgres::PgRow>> {
        let purchases = sqlx::query(
            "
                SELECT p.id, p.user_id, p.name, p.cost
                FROM purchases p
                WHERE p.status = 'Planned'
                    AND p.reminded = FALSE
                    AND p.created_at <= NOW() - INTERVAL '3 days'
            "
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(purchases)
    }

    async fn update_reminded_purchases(&self, purchases_id: i64) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE purchases SET reminded = TRUE WHERE id = $1",
        ).bind(purchases_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

}