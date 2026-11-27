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

#[derive(Debug)]
pub enum Command {
    Stop,
    ResyncSessions,
}

impl Command {
    pub(crate) fn receiver() -> CommandReceiver {
        let (tx, rx) = mpsc::channel(100);
        CommandReceiver::new(CommandSender::new(tx), rx)
    }
}

#[derive(Debug, Clone)]
pub struct CommandSender {
    tx: mpsc::Sender<Command>,
}

impl CommandSender {
    pub(crate) const fn new(tx: mpsc::Sender<Command>) -> Self {
        Self { tx }
    }

    pub(crate) async fn send(&self, command: Command) -> Result<()> {
        self.tx.send(command).await.map_err(Error::from)
    }
}

#[derive(Debug)]
pub struct CommandReceiver {
    sender: CommandSender,
    rx: mpsc::Receiver<Command>,
}

impl CommandReceiver {
    pub(crate) const fn new(sender: CommandSender, rx: mpsc::Receiver<Command>) -> Self {
        Self { sender, rx }
    }

    pub(crate) fn sender(&self) -> CommandSender {
        self.sender.clone()
    }

    pub(crate) async fn recv(&mut self) -> Option<Command> {
        self.rx.recv().await
    }
}
