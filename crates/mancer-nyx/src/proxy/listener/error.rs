use super::{CommandError, EventError};
use crate::proxy::session;
use derive_more::{Display, From};
use tokio_websockets::Error as WebSocketError;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Command(CommandError),
    #[from]
    Event(EventError),
    #[from]
    Session(session::Error),
    #[from]
    Io(std::io::Error),
    #[from]
    WebSocket(WebSocketError),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Command(e) => Some(e),
            Self::Event(e) => Some(e),
            Self::Session(e) => Some(e),
            Self::Io(e) => Some(e),
            Self::WebSocket(e) => Some(e),
        }
    }
}
