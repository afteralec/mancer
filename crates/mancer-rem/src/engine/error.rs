use super::{snapshots::Error as SnapshotsError, EventError, SignalError};
use derive_more::{Display, From};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Signal(SignalError),
    #[from]
    Event(EventError),
    #[from]
    Snapshots(SnapshotsError),
    #[from]
    Io(std::io::Error),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Signal(e) => Some(e),
            Self::Event(e) => Some(e),
            Self::Snapshots(e) => Some(e),
            Self::Io(e) => Some(e),
        }
    }
}
