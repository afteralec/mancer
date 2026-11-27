use derive_more::{Display, From};
use tokio::sync::mpsc;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Send(mpsc::error::SendError<Command>),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Send(e) => Some(e),
        }
    }
}

pub fn pair() -> (Sender, Receiver) {
    Command::pair()
}

#[derive(Debug)]
pub enum Command {
    Stop,
}

impl Command {
    pub(crate) fn pair() -> (Sender, Receiver) {
        let (tx, rx) = mpsc::channel(100);
        (Self::sender(tx), Self::receiver(rx))
    }

    pub(crate) const fn sender(tx: mpsc::Sender<Self>) -> Sender {
        Sender::new(tx)
    }

    pub(crate) const fn receiver(rx: mpsc::Receiver<Self>) -> Receiver {
        Receiver::new(rx)
    }
}

#[derive(Debug, Clone)]
pub struct Sender {
    tx: mpsc::Sender<Command>,
}

impl Sender {
    pub(crate) const fn new(tx: mpsc::Sender<Command>) -> Self {
        Self { tx }
    }

    pub(crate) async fn send(&self, command: Command) -> Result<()> {
        self.tx.send(command).await.map_err(Error::from)
    }
}

#[derive(Debug)]
pub struct Receiver {
    rx: mpsc::Receiver<Command>,
}

impl Receiver {
    pub(crate) const fn new(rx: mpsc::Receiver<Command>) -> Self {
        Self { rx }
    }

    pub(crate) async fn recv(&mut self) -> Option<Command> {
        self.rx.recv().await
    }
}
