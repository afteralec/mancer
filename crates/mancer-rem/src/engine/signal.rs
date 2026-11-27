use derive_more::{Display, From};
use tokio::sync::mpsc;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Send(mpsc::error::SendError<Signal>),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Send(e) => Some(e),
        }
    }
}

#[derive(Debug)]
pub enum Signal {
    Stop,
    Disconnected {
        player_id: mancer_common::player::Id,
        reason: mancer_common::player::DisconnectReason,
    },
    NewPlayer(mancer_common::player::Id),
    Sessions(Vec<mancer_common::player::Id>),
    Action(mancer_common::player::Action),
}

impl Signal {
    pub(crate) fn pair() -> (Sender, Receiver) {
        let (tx, rx) = mpsc::channel(1000);
        (Self::sender(tx), Self::receiver(rx))
    }

    pub(crate) const fn sender(tx: mpsc::Sender<Self>) -> Sender {
        Sender::new(tx)
    }

    pub(crate) const fn receiver(rx: mpsc::Receiver<Self>) -> Receiver {
        Receiver::new(rx)
    }
}

#[derive(Debug)]
pub struct Sender {
    tx: mpsc::Sender<Signal>,
}

impl Sender {
    pub(crate) const fn new(tx: mpsc::Sender<Signal>) -> Self {
        Self { tx }
    }

    pub(crate) async fn send(&self, signal: Signal) -> Result<()> {
        self.tx.send(signal).await.map_err(Error::from)
    }
}

#[derive(Debug)]
pub struct Receiver {
    rx: mpsc::Receiver<Signal>,
}

impl Receiver {
    pub(crate) const fn new(rx: mpsc::Receiver<Signal>) -> Self {
        Self { rx }
    }

    pub(crate) async fn recv(&mut self) -> Option<Signal> {
        self.rx.recv().await
    }
}
