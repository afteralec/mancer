use derive_more::{Display, From};
use tokio::sync::mpsc;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Send(mpsc::error::SendError<Message>),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Send(e) => Some(e),
        }
    }
}

#[derive(Debug)]
pub enum Message {
    Broadcast(Vec<mancer_common::player::Message>),
}

impl Message {
    pub(crate) fn receiver() -> MessageReceiver {
        let (tx, rx) = mpsc::channel(100);
        MessageReceiver::new(MessageSender::new(tx), rx)
    }
}

#[derive(Debug, Clone)]
pub struct MessageSender {
    tx: mpsc::Sender<Message>,
}

impl MessageSender {
    pub(crate) const fn new(tx: mpsc::Sender<Message>) -> Self {
        Self { tx }
    }

    pub(crate) async fn send(&self, message: Message) -> Result<()> {
        self.tx.send(message).await.map_err(Error::from)
    }
}

#[derive(Debug)]
pub struct MessageReceiver {
    sender: MessageSender,
    rx: mpsc::Receiver<Message>,
}

impl MessageReceiver {
    pub(crate) const fn new(sender: MessageSender, rx: mpsc::Receiver<Message>) -> Self {
        Self { sender, rx }
    }

    pub(crate) fn sender(&self) -> MessageSender {
        self.sender.clone()
    }

    pub(crate) async fn recv(&mut self) -> Option<Message> {
        self.rx.recv().await
    }
}
