use derive_more::{Display, From};
use mancer_common::pb;
use tokio::sync::broadcast;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Send(broadcast::error::SendError<pb::Broadcast>),
    #[from]
    String(String),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Send(e) => Some(e),
            Self::String(_) => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Broadcast(pb::Broadcast);

impl From<Vec<mancer_common::player::Message>> for Broadcast {
    fn from(messages: Vec<mancer_common::player::Message>) -> Self {
        Self(messages.into())
    }
}

impl TryFrom<Broadcast> for Vec<mancer_common::player::Message> {
    type Error = mancer_common::player::MessageError;

    fn try_from(broadcast: Broadcast) -> std::result::Result<Self, Self::Error> {
        broadcast.into_inner().try_into()
    }
}

impl Broadcast {
    pub(crate) fn into_inner(self) -> pb::Broadcast {
        self.0
    }

    pub(crate) fn pair() -> (Emitter, Receiver) {
        let (tx, rx) = broadcast::channel(128);
        (Self::emitter(tx), Self::receiver(rx))
    }

    pub(crate) const fn emitter(tx: broadcast::Sender<pb::Broadcast>) -> Emitter {
        Emitter::new(tx)
    }

    pub(crate) const fn receiver(rx: broadcast::Receiver<pb::Broadcast>) -> Receiver {
        Receiver::new(rx)
    }
}

#[derive(Debug, Clone)]
pub struct Emitter {
    tx: broadcast::Sender<pb::Broadcast>,
}

impl Emitter {
    pub(crate) const fn new(tx: broadcast::Sender<pb::Broadcast>) -> Self {
        Self { tx }
    }

    pub(crate) fn emit(&self, broadcast: Broadcast) -> Result<()> {
        self.tx.send(broadcast.into_inner())?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct Receiver {
    rx: broadcast::Receiver<pb::Broadcast>,
}

impl Receiver {
    pub(crate) const fn new(rx: broadcast::Receiver<pb::Broadcast>) -> Self {
        Self { rx }
    }

    pub(crate) fn resubscribe(&self) -> broadcast::Receiver<pb::Broadcast> {
        self.rx.resubscribe()
    }
}
