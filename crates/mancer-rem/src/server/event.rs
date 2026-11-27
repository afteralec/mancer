use derive_more::{Display, From};
use mancer_common::pb;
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
    NewPlayer(mancer_common::player::Id),
    Disconnected {
        player_id: mancer_common::player::Id,
        reason: mancer_common::player::DisconnectReason,
    },
    Action(pb::Action),
    Holding,
    Sessions(Vec<mancer_common::player::Id>),
}

impl Event {
    pub(crate) fn pair() -> (Emitter, Receiver) {
        let (tx, rx) = mpsc::channel(128);
        (Self::emitter(tx), Self::receiver(rx))
    }

    pub(crate) const fn emitter(tx: mpsc::Sender<Self>) -> Emitter {
        Emitter::new(tx)
    }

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

    pub(crate) fn try_recv(&mut self) -> Option<Event> {
        self.rx.try_recv().ok()
    }
}
