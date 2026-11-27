use crate::engine::{snapshots::Snapshot, state::Players};
use std::sync::Arc;
use tokio::{sync::watch, task::JoinHandle, time::Interval};

/// Owns the snapshot interval, the watch channel, and the watch task.
///
/// `run` still owns `Players`. This borrows it when a capture is due.
pub struct Snapshots {
    interval: Interval,
    generation: u64,
    tx: watch::Sender<Arc<Snapshot>>,
    written: watch::Receiver<u64>,
    handle: JoinHandle<()>,
}

impl Snapshots {
    #[must_use]
    pub(crate) const fn new(
        interval: Interval,
        generation: u64,
        tx: watch::Sender<Arc<Snapshot>>,
        written: watch::Receiver<u64>,
        handle: JoinHandle<()>,
    ) -> Self {
        Self {
            interval,
            generation,
            tx,
            written,
            handle,
        }
    }

    /// Waits until the next capture is due. Dropping this future does not reset the interval.
    pub(crate) async fn due(&mut self) {
        self.interval.tick().await;
    }

    /// Publishes a generation and returns its number. The watch does not block this call.
    pub(crate) fn publish(&mut self, players: &Players) -> u64 {
        self.generation += 1;
        let generation = self.generation;
        let snapshot = Arc::new(Snapshot::from((players, generation)));
        if self.tx.send(snapshot).is_err() {
            tracing::error!("snapshot watch stopped");
        }
        generation
    }

    /// Publishes the final generation and waits until the watch has logged it.
    pub(crate) async fn shutdown(&mut self, players: &Players) {
        let generation = self.publish(players);
        while *self.written.borrow() < generation {
            if self.written.changed().await.is_err() {
                tracing::error!("snapshot watch stopped before generation {generation}");
                break;
            }
        }
    }
}

impl Drop for Snapshots {
    fn drop(&mut self) {
        self.handle.abort();
    }
}
