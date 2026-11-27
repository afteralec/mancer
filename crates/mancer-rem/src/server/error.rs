use crate::server::{BroadcastError, CommandError, EventError};
use derive_more::{Display, From};
use tokio::sync::mpsc;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Broadcast(BroadcastError),
    #[from]
    Command(CommandError),
    #[from]
    Event(EventError),
    #[from]
    SendUnit(mpsc::error::SendError<()>),
    #[from]
    Join(tokio::task::JoinError),
    #[from]
    Transport(tonic::transport::Error),
    #[from]
    String(String),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Broadcast(e) => Some(e),
            Self::Command(e) => Some(e),
            Self::Event(e) => Some(e),
            Self::SendUnit(e) => Some(e),
            Self::Join(e) => Some(e),
            Self::Transport(e) => Some(e),
            Self::String(_) => None,
        }
    }
}
