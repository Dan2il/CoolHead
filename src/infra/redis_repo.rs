use std::sync::Arc;
use serde::de::DeserializeOwned;
use serde::Serialize;
use redis::AsyncCommands;

#[derive(Clone)]
pub struct RedisRepo {
    red: Arc<redis::Client>,
}

impl RedisRepo {
    pub fn new(client: redis::Client) -> Self {
        Self { red: Arc::new(client) }
    }

    pub async fn get_state<T: DeserializeOwned>(
        &self,
        user_id: i64,
    ) -> redis::RedisResult<Option<T>> {
            let mut conn = self.red.get_multiplexed_async_connection().await?;
            let key = format!("state:{user_id}");
            let data: Option<String> = conn.get(
                &key,
            ).await?;
            tracing::info!("Redis GET {key:?} = {:?}", data);


            Ok((data.map(|json| serde_json::from_str(&json).unwrap())))
        }

        pub async fn set_state<T: Serialize>(
            &self,
            user_id: i64,
            state: &T,
        ) -> redis::RedisResult<()>{
            let mut conn = self.red.get_multiplexed_async_connection().await?;
            let json = serde_json::to_string(state).unwrap();
            let key = format!("state:{user_id}");
            tracing::info!("Redis SET {key:?} = {json:?}");
            conn.set(key, json).await
        }

        pub async fn del_state(&self, user_id: i64) -> redis::RedisResult<()> {
            let mut conn = self.red.get_multiplexed_async_connection().await?;
            let key = format!("state:{user_id}");
            tracing::info!("Redis DEL {key:?}");
            conn.del(key).await
        }
}