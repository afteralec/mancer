use crate::{
    cache::Cache,
    engine::{
        snapshots::{watch, Snapshot, Snapshots},
        state::Players,
    },
};
use derive_more::{Display, From};
use mancer_common::env;
use std::{sync::Arc, time::Duration};
use tokio::{
    spawn,
    sync::watch::channel,
    time::{interval_at, Instant, MissedTickBehavior},
};

const INTERVAL_ENV: &str = "SNAPSHOT_INTERVAL_SECS";
const DEFAULT_INTERVAL_SECS: u64 = 5;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    MissingCache,
    #[from]
    Cache(crate::cache::Error),
    #[from]
    Decode(serde_json::Error),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::MissingCache => None,
            Self::Cache(err) => Some(err),
            Self::Decode(err) => Some(err),
        }
    }
}

pub struct Builder {
    interval: Duration,
    generation: u64,
    cache: Option<Cache>,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(DEFAULT_INTERVAL_SECS),
            generation: 0,
            cache: None,
        }
    }
}

impl Builder {
    pub(crate) fn new() -> Self {
        let secs = env::get(INTERVAL_ENV, &DEFAULT_INTERVAL_SECS.to_string())
            .parse::<u64>()
            .unwrap_or(DEFAULT_INTERVAL_SECS);

        Self {
            interval: Duration::from_secs(secs.max(1)),
            ..Self::default()
        }
    }

    #[must_use]
    pub(crate) fn cache(mut self, cache: Cache) -> Self {
        self.cache = Some(cache);
        self
    }

    #[must_use]
    pub(crate) const fn generation(mut self, generation: u64) -> Self {
        self.generation = generation;
        self
    }

    pub(crate) fn watch(self) -> Result<Snapshots> {
        let cache = self.cache.ok_or(Error::MissingCache)?;
        let mut interval = interval_at(Instant::now() + self.interval, self.interval);
        interval.set_missed_tick_behavior(MissedTickBehavior::Delay);

        let (tx, rx) = channel(Arc::new(Snapshot::from((&Players::new(), 0))));
        let (written_tx, written) = channel(0);
        let handle = spawn(watch(rx, written_tx, cache));

        Ok(Snapshots::new(
            interval,
            self.generation,
            tx,
            written,
            handle,
        ))
    }
}

pub fn builder() -> Builder {
    Builder::new()
}
