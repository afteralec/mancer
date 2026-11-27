use derive_more::{Display, From};
use mancer_common::player;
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
    NewPlayer(player::Id),
    Action(player::Action),
    Disconnected {
        player_id: player::Id,
        reason: player::DisconnectReason,
    },
    Sessions(Vec<player::Id>),
    Stopped,
}

impl Event {
    #[must_use]
    pub(crate) fn receiver() -> EventReceiver {
        let (tx, rx) = mpsc::channel(100);
        EventReceiver::new(EventEmitter::new(tx), rx)
    }
}

#[derive(Debug, Clone)]
pub struct EventEmitter {
    tx: mpsc::Sender<Event>,
}

impl EventEmitter {
    pub(crate) const fn new(tx: mpsc::Sender<Event>) -> Self {
        Self { tx }
    }

    pub(crate) async fn emit(&self, event: Event) -> Result<()> {
        self.tx.send(event).await.map_err(Error::from)
    }
}

#[derive(Debug)]
pub struct EventReceiver {
    emitter: EventEmitter,
    rx: mpsc::Receiver<Event>,
}

impl EventReceiver {
    pub(crate) const fn new(emitter: EventEmitter, rx: mpsc::Receiver<Event>) -> Self {
        Self { emitter, rx }
    }

    pub(crate) fn emitter(&self) -> EventEmitter {
        self.emitter.clone()
    }

    pub(crate) async fn recv(&mut self) -> Option<Event> {
        self.rx.recv().await
    }
}
