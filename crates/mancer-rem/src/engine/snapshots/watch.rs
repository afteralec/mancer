use crate::{
    cache::Cache,
    engine::snapshots::{Snapshot, KEY},
};
use std::sync::Arc;
use tokio::sync::watch;

pub async fn watch(
    mut snapshots: watch::Receiver<Arc<Snapshot>>,
    written: watch::Sender<u64>,
    cache: Cache,
) {
    loop {
        if snapshots.changed().await.is_err() {
            break;
        }
        let snapshot = Arc::clone(&snapshots.borrow_and_update());
        let bytes = match snapshot.as_bytes() {
            Ok(bytes) => bytes,
            Err(err) => {
                tracing::error!("snapshot encode failed: {err}");
                continue;
            }
        };
        if let Err(err) = cache.set(KEY, &bytes).await {
            tracing::error!("snapshot write failed: {err}");
            continue;
        }
        tracing::info!(
            "snapshot write key={KEY} generation={} bytes={} player_ids={:?}",
            snapshot.generation,
            bytes.len(),
            snapshot.player_ids
        );
        let _ = written.send(snapshot.generation);
    }
}
