use crate::{
    cache::Cache,
    engine::{
        snapshots::{Error, Snapshot, KEY},
        state::Players,
    },
};

pub async fn load(cache: &Cache) -> Result<Snapshot, Error> {
    let Some(bytes) = cache.get(KEY).await? else {
        tracing::info!("snapshot load key={KEY} generation=0 player_ids=[]");
        return Ok(Snapshot::from((&Players::new(), 0)));
    };

    let snapshot = Snapshot::try_from(bytes.as_slice())?;
    tracing::info!(
        "snapshot load key={KEY} generation={} player_ids={:?}",
        snapshot.generation,
        snapshot.player_ids
    );
    Ok(snapshot)
}
