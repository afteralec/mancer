use crate::proxy::{
    session::{auth::Error as AuthError, CommandError, EventError},
    stream::Error as StreamError,
};
use derive_more::{Display, From};
use std::env;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, From, Display)]
pub enum Error {
    #[from]
    Command(CommandError),
    #[from]
    Event(EventError),
    #[from]
    Env(env::VarError),
    #[from]
    Auth(AuthError),
    #[from]
    Stream(StreamError),
    #[from]
    Io(std::io::Error),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Command(e) => Some(e),
            Self::Event(e) => Some(e),
            Self::Env(e) => Some(e),
            Self::Auth(e) => Some(e),
            Self::Stream(e) => Some(e),
            Self::Io(e) => Some(e),
        }
    }
}
