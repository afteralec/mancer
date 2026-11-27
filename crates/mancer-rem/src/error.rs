use crate::CommandError;
use derive_more::{Display, From};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Cache(crate::cache::Error),
    #[from]
    Engine(crate::engine::Error),
    #[from]
    Server(crate::server::Error),
    #[from]
    Command(CommandError),
    #[from]
    Join(tokio::task::JoinError),
    #[from]
    Io(std::io::Error),
    #[from]
    Transport(tonic::transport::Error),
    Status(Box<tonic::Status>),
}

impl From<tonic::Status> for Error {
    fn from(status: tonic::Status) -> Self {
        Self::Status(Box::new(status))
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Cache(e) => Some(e),
            Self::Engine(e) => Some(e),
            Self::Server(e) => Some(e),
            Self::Command(e) => Some(e),
            Self::Join(e) => Some(e),
            Self::Io(e) => Some(e),
            Self::Transport(e) => Some(e),
            Self::Status(e) => Some(e.as_ref()),
        }
    }
}
