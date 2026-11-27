use crate::cache::{Cache, Result};
use mancer_common::env;

const REDIS_URL_ENV: &str = "REDIS_URL";
const DEFAULT_REDIS_URL: &str = "redis://rem-redis:6379";

pub struct Builder {
    url: String,
}

impl Builder {
    pub(crate) fn new() -> Self {
        Self {
            url: env::get(REDIS_URL_ENV, DEFAULT_REDIS_URL),
        }
    }

    pub(crate) async fn connect(self) -> Result<Cache> {
        let client = redis::Client::open(self.url)?;
        let mut connection = client.get_multiplexed_async_connection().await?;
        redis::cmd("PING")
            .query_async::<String>(&mut connection)
            .await?;
        tracing::info!("Cache connected");
        Ok(Cache::new(connection))
    }
}

pub fn builder() -> Builder {
    Builder::new()
}
