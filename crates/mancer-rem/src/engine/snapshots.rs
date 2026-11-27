mod builder;
mod facade;
mod load;
mod snapshot;
mod start;
mod watch;

const KEY: &str = "snapshot:current";

use builder::builder;
use facade::Snapshots;
use watch::watch;

pub use builder::Error;
pub use load::load;
pub use snapshot::Snapshot;
pub use start::start;
