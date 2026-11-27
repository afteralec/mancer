mod builder;
mod command;
mod error;
mod event;
mod facade;
mod listener;
mod message;
mod run;
mod session;
mod spawn;
mod start;
mod stream;

use listener::{Event as ListenerEvent, Listener};
use session::Event as SessionEvent;

pub use builder::builder;
pub use error::{Error, Result};
pub use event::Event;
pub use facade::Proxy;
pub use session::Session;
pub use start::start;
pub use stream::Stream;

const DEFAULT_TELNET_PORT: u16 = 23;
const DEFAULT_WEBSOCKET_PORT: u16 = 81;
