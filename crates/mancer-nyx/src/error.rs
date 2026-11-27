use crate::{config::Error as ConfigError, CommandError};
use derive_more::{Display, From};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Config(ConfigError),
    #[from]
    Proxy(crate::proxy::Error),
    #[from]
    Server(crate::server::Error),
    #[from]
    Command(CommandError),
    #[from]
    Join(tokio::task::JoinError),
    #[from]
    Io(std::io::Error),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(e) => Some(e),
            Self::Proxy(e) => Some(e),
            Self::Server(e) => Some(e),
            Self::Command(e) => Some(e),
            Self::Join(e) => Some(e),
            Self::Io(e) => Some(e),
        }
    }
}
