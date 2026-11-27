use crate::cache::{builder, Cache, Result};

pub async fn start() -> Result<Cache> {
    tracing::info!("Cache starting...");
    builder().connect().await
}
