use crate::server::Broadcast;
use derive_more::{Display, From};
use tokio::sync::mpsc;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Send(mpsc::error::SendError<Event>),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Send(e) => Some(e),
        }
    }
}

#[derive(Debug)]
pub enum Event {
    Broadcast(Broadcast),
    HoldPlease,
    ReleaseHold,
    ResyncSessions,
}

impl Event {
    #[must_use]
    pub(crate) fn pair() -> (Emitter, Receiver) {
        let (tx, rx) = mpsc::channel(128);
        (Self::emitter(tx), Self::receiver(rx))
    }

    #[must_use]
    pub(crate) const fn emitter(tx: mpsc::Sender<Self>) -> Emitter {
        Emitter::new(tx)
    }

    #[must_use]
    pub(crate) const fn receiver(rx: mpsc::Receiver<Self>) -> Receiver {
        Receiver::new(rx)
    }
}

#[derive(Debug, Clone)]
pub struct Emitter {
    tx: mpsc::Sender<Event>,
}

impl Emitter {
    pub(crate) const fn new(tx: mpsc::Sender<Event>) -> Self {
        Self { tx }
    }

    pub(crate) async fn emit(&self, event: Event) -> Result<()> {
        self.tx.send(event).await.map_err(Error::from)
    }
}

#[derive(Debug)]
pub struct Receiver {
    rx: mpsc::Receiver<Event>,
}

impl Receiver {
    pub(crate) const fn new(rx: mpsc::Receiver<Event>) -> Self {
        Self { rx }
    }

    pub(crate) async fn recv(&mut self) -> Option<Event> {
        self.rx.recv().await
    }
}
