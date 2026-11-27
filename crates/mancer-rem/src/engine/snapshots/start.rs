use crate::{
    cache::Cache,
    engine::snapshots::{builder, Error, Snapshots},
};

pub fn start(cache: Cache, generation: u64) -> Result<Snapshots, Error> {
    builder().cache(cache).generation(generation).watch()
}
