use derive_more::{Display, From};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, From)]
pub enum Error {
    #[display("invalid disconnect reason: {_0}")]
    #[from]
    Invalid(i32),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Invalid(_) => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisconnectReason {
    Quit,
    Disconnected,
}

impl From<DisconnectReason> for i32 {
    fn from(value: DisconnectReason) -> Self {
        match value {
            DisconnectReason::Quit => 1,
            DisconnectReason::Disconnected => 2,
        }
    }
}

impl TryFrom<i32> for DisconnectReason {
    type Error = Error;

    fn try_from(value: i32) -> Result<Self> {
        match value {
            1 => Ok(Self::Quit),
            2 => Ok(Self::Disconnected),
            _ => Err(value.into()),
        }
    }
}
