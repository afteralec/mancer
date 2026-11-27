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
}

impl Command {
    pub(crate) fn receiver() -> Receiver {
        let (tx, rx) = mpsc::channel(100);
        Receiver::new(Sender::new(tx), rx)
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
    sender: Sender,
    rx: mpsc::Receiver<Command>,
}

impl Receiver {
    pub(crate) const fn new(sender: Sender, rx: mpsc::Receiver<Command>) -> Self {
        Self { sender, rx }
    }

    pub(crate) async fn recv(&mut self) -> Option<Command> {
        self.rx.recv().await
    }

    pub(crate) fn sender(&self) -> Sender {
        self.sender.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{timeout, Duration};

    #[tokio::test]
    async fn test_command_receiver_creation() {
        let receiver = Command::receiver();

        assert_eq!(receiver.sender().tx.capacity(), 100);
    }

    #[tokio::test]
    async fn test_sender_new() {
        let (tx, _rx) = mpsc::channel(50);
        let sender = Sender::new(tx);

        assert_eq!(sender.tx.capacity(), 50);
    }

    #[tokio::test]
    async fn test_send_and_receive_shutdown_command() -> Result<()> {
        let mut receiver = Command::receiver();
        let sender = receiver.sender();

        sender.send(Command::Stop).await?;

        let command = receiver.recv().await;
        assert!(command.is_some());
        assert!(matches!(command, Some(Command::Stop)));

        Ok(())
    }

    #[tokio::test]
    async fn test_receiver_new() {
        let (tx, rx) = mpsc::channel(10);
        let sender = Sender::new(tx);
        let receiver = Receiver::new(sender.clone(), rx);

        assert!(receiver.sender().tx.same_channel(&sender.tx));
    }

    #[tokio::test]
    async fn test_receiver_sender_clone() {
        let mut receiver = Command::receiver();
        let sender1 = receiver.sender();
        let sender2 = receiver.sender();

        let _ = sender1.send(Command::Stop).await;
        let _ = sender2.send(Command::Stop).await;

        let cmd1 = receiver.recv().await;
        let cmd2 = receiver.recv().await;

        assert!(cmd1.is_some());
        assert!(cmd2.is_some());
    }

    #[tokio::test]
    async fn test_send_error_when_receiver_dropped() {
        let receiver = Command::receiver();
        let sender = receiver.sender();

        drop(receiver);

        let result = sender.send(Command::Stop).await;
        assert!(result.is_err());
        assert!(matches!(result, Err(Error::Send(_))));
    }

    #[tokio::test]
    async fn test_multiple_commands_in_order() -> Result<()> {
        let mut receiver = Command::receiver();
        let sender = receiver.sender();

        sender.send(Command::Stop).await?;
        sender.send(Command::Stop).await?;
        sender.send(Command::Stop).await?;

        for _ in 0..3 {
            let cmd = receiver.recv().await;
            assert!(cmd.is_some());
            assert!(matches!(cmd, Some(Command::Stop)));
        }

        Ok(())
    }

    #[tokio::test]
    async fn test_recv_timeout_when_no_messages() {
        let mut receiver = Command::receiver();

        let result = timeout(Duration::from_millis(10), receiver.recv()).await;
        assert!(result.is_err());
    }
}
