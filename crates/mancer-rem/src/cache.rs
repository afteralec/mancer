mod builder;
mod error;
mod facade;
mod start;

// Private API
use builder::builder;
use error::Result;

pub use error::Error;
pub use facade::Cache;
pub use start::start;
