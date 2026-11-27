use crate::{
    cache::Cache,
    engine::{builder, snapshots, Engine, Result},
};

pub async fn start(cache: Cache) -> Result<Engine> {
    let snapshot = snapshots::load(&cache).await?;
    Ok(builder().run(cache, snapshot))
}
