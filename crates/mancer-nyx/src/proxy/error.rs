use crate::proxy::{
    command::Error as CommandError, event::Error as EventError, listener::Error as ListenerError,
    message::Error as MessageError, session::ManagerError as SessionManagerError,
};
use derive_more::{Display, From};
use tokio::task::JoinError;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Io(std::io::Error),
    #[from]
    SessionManager(SessionManagerError),
    #[from]
    Listener(ListenerError),
    #[from]
    Event(EventError),
    #[from]
    Message(MessageError),
    #[from]
    Join(JoinError),
    #[from]
    Command(CommandError),
    #[display("assets are required")]
    Assets,
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::SessionManager(e) => Some(e),
            Self::Listener(e) => Some(e),
            Self::Event(e) => Some(e),
            Self::Message(e) => Some(e),
            Self::Join(e) => Some(e),
            Self::Command(e) => Some(e),
            Self::Assets => None,
        }
    }
}
