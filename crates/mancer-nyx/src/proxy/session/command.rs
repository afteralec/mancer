use derive_more::{Display, From};
use tokio::sync::{broadcast, mpsc};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Send(mpsc::error::SendError<Command>),
    #[from]
    SendBroadcast(broadcast::error::SendError<Command>),
    #[from]
    RecvBroadcast(broadcast::error::RecvError),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Send(e) => Some(e),
            Self::SendBroadcast(e) => Some(e),
            Self::RecvBroadcast(e) => Some(e),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Command {
    Stop,
    Write(Vec<String>),
    WriteAndQuit(Vec<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    Stopped,
    WriteError,
    Quit,
}

impl Command {
    pub(crate) fn receiver() -> CommandReceiver {
        let (tx, rx) = mpsc::channel(100);
        CommandReceiver::new(CommandSender::new(tx), rx)
    }

    pub(crate) fn broadcast_receiver() -> CommandBroadcastReceiver {
        let (tx, rx) = broadcast::channel(100);
        CommandBroadcastReceiver::new(CommandBroadcastSender::new(tx), rx)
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

#[derive(Debug, Clone)]
pub struct CommandBroadcastSender {
    tx: broadcast::Sender<Command>,
}

impl CommandBroadcastSender {
    pub(crate) const fn new(tx: broadcast::Sender<Command>) -> Self {
        Self { tx }
    }

    pub(crate) fn broadcast(&self, command: Command) -> Result<usize> {
        self.tx.send(command).map_err(Error::from)
    }
}

#[derive(Debug)]
pub struct CommandBroadcastReceiver {
    sender: CommandBroadcastSender,
    rx: broadcast::Receiver<Command>,
}

impl CommandBroadcastReceiver {
    pub(crate) const fn new(
        sender: CommandBroadcastSender,
        rx: broadcast::Receiver<Command>,
    ) -> Self {
        Self { sender, rx }
    }

    pub(crate) fn sender(&self) -> CommandBroadcastSender {
        self.sender.clone()
    }

    pub(crate) fn resubscribe(&self) -> Self {
        Self::new(self.sender.clone(), self.rx.resubscribe())
    }

    pub(crate) async fn recv(&mut self) -> Result<Command> {
        self.rx.recv().await.map_err(Error::from)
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
    async fn test_command_broadcast_receiver_creation() {
        let receiver = Command::broadcast_receiver();

        assert_eq!(receiver.sender().tx.receiver_count(), 1);
    }

    #[tokio::test]
    async fn test_sender_new() {
        let (tx, _rx) = mpsc::channel(50);
        let sender = CommandSender::new(tx);

        assert_eq!(sender.tx.capacity(), 50);
    }

    #[tokio::test]
    async fn test_broadcast_sender_new() {
        let (tx, _rx) = broadcast::channel(50);
        let sender = CommandBroadcastSender::new(tx);

        // broadcast::Sender doesn't have capacity(), but we can verify it exists
        assert_eq!(sender.tx.receiver_count(), 1);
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
    async fn test_send_and_receive_write_command() -> Result<()> {
        let mut receiver = Command::receiver();
        let sender = receiver.sender();
        let messages = vec!["hello".to_string(), "world".to_string()];

        sender.send(Command::Write(messages.clone())).await?;

        let command = receiver.recv().await;
        assert!(command.is_some());
        assert!(matches!(command, Some(Command::Write(msgs)) if msgs == messages));

        Ok(())
    }

    #[tokio::test]
    async fn test_broadcast_and_receive_shutdown_command() -> Result<()> {
        let mut receiver = Command::broadcast_receiver();
        let sender = receiver.sender();

        let subscriber_count = sender.broadcast(Command::Stop)?;
        assert_eq!(subscriber_count, 1);

        let command = receiver.recv().await?;
        assert!(matches!(command, Command::Stop));

        Ok(())
    }

    #[tokio::test]
    async fn test_broadcast_and_receive_write_command() -> Result<()> {
        let mut receiver = Command::broadcast_receiver();
        let sender = receiver.sender();
        let messages = vec!["broadcast".to_string(), "test".to_string()];

        let subscriber_count = sender.broadcast(Command::Write(messages.clone()))?;
        assert_eq!(subscriber_count, 1);

        let command = receiver.recv().await?;
        assert!(matches!(command, Command::Write(msgs) if msgs == messages));

        Ok(())
    }

    #[tokio::test]
    async fn test_receiver_new() {
        let (tx, rx) = mpsc::channel(10);
        let sender = CommandSender::new(tx);
        let receiver = CommandReceiver::new(sender.clone(), rx);

        assert!(receiver.sender().tx.same_channel(&sender.tx));
    }

    #[tokio::test]
    async fn test_broadcast_receiver_new() {
        let (tx, rx) = broadcast::channel(10);
        let sender = CommandBroadcastSender::new(tx);
        let receiver = CommandBroadcastReceiver::new(sender.clone(), rx);

        assert!(receiver.sender().tx.same_channel(&sender.tx));
    }

    #[tokio::test]
    async fn test_receiver_sender_clone() -> Result<()> {
        let mut receiver = Command::receiver();
        let sender1 = receiver.sender();
        let sender2 = receiver.sender();

        sender1.send(Command::Stop).await?;
        sender2
            .send(Command::Write(vec!["test".to_string()]))
            .await?;

        let cmd1 = receiver.recv().await;
        let cmd2 = receiver.recv().await;

        assert!(cmd1.is_some());
        assert!(cmd2.is_some());
        assert!(matches!(cmd1, Some(Command::Stop)));
        assert!(matches!(cmd2, Some(Command::Write(_))));

        Ok(())
    }

    #[tokio::test]
    async fn test_broadcast_receiver_sender_clone() -> Result<()> {
        let mut receiver = Command::broadcast_receiver();
        let sender1 = receiver.sender();
        let sender2 = receiver.sender();

        // Both senders are the same broadcast sender
        sender1.broadcast(Command::Stop)?;
        sender2.broadcast(Command::Write(vec!["test".to_string()]))?;

        // In broadcast channels, all messages are delivered to all receivers
        let cmd1 = receiver.recv().await?;
        let cmd2 = receiver.recv().await?;

        // We should receive both messages in order
        assert!(matches!(cmd1, Command::Stop));
        assert!(matches!(cmd2, Command::Write(_)));

        Ok(())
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
    async fn test_broadcast_multiple_receivers() -> Result<()> {
        let mut receiver1 = Command::broadcast_receiver();
        let sender = receiver1.sender();

        // Create a second receiver using the same sender
        let mut receiver2 = CommandBroadcastReceiver::new(sender.clone(), sender.tx.subscribe());

        let subscriber_count = sender.broadcast(Command::Stop)?;
        assert_eq!(subscriber_count, 2);

        let cmd1 = receiver1.recv().await?;
        let cmd2 = receiver2.recv().await?;

        assert!(matches!(cmd1, Command::Stop));
        assert!(matches!(cmd2, Command::Stop));

        Ok(())
    }

    #[tokio::test]
    async fn test_multiple_commands_in_order() -> Result<()> {
        let mut receiver = Command::receiver();
        let sender = receiver.sender();

        sender.send(Command::Stop).await?;
        sender
            .send(Command::Write(vec!["first".to_string()]))
            .await?;
        sender
            .send(Command::Write(vec![
                "second".to_string(),
                "third".to_string(),
            ]))
            .await?;

        let cmd1 = receiver.recv().await;
        let cmd2 = receiver.recv().await;
        let cmd3 = receiver.recv().await;

        assert!(matches!(cmd1, Some(Command::Stop)));
        assert!(matches!(cmd2, Some(Command::Write(msgs)) if msgs.len() == 1));
        assert!(matches!(cmd3, Some(Command::Write(msgs)) if msgs.len() == 2));

        Ok(())
    }

    #[tokio::test]
    async fn test_recv_timeout_when_no_messages() {
        let mut receiver = Command::receiver();

        let result = timeout(Duration::from_millis(10), receiver.recv()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_broadcast_recv_timeout_when_no_messages() {
        let mut receiver = Command::broadcast_receiver();

        let result = timeout(Duration::from_millis(10), receiver.recv()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_broadcast_error_types() {
        let mut receiver = Command::broadcast_receiver();
        let sender = receiver.sender();

        let result = sender.broadcast(Command::Stop);
        assert!(result.is_ok());
        assert!(matches!(result, Ok(1)));

        let cmd = receiver.recv().await;
        assert!(cmd.is_ok());
        assert!(matches!(cmd, Ok(Command::Stop)));
    }

    #[tokio::test]
    async fn test_write_command_with_empty_vec() -> Result<()> {
        let mut receiver = Command::receiver();
        let sender = receiver.sender();

        sender.send(Command::Write(vec![])).await?;

        let command = receiver.recv().await;
        assert!(command.is_some());
        assert!(matches!(command, Some(Command::Write(msgs)) if msgs.is_empty()));

        Ok(())
    }

    #[tokio::test]
    async fn test_write_command_with_multiple_strings() -> Result<()> {
        let mut receiver = Command::receiver();
        let sender = receiver.sender();
        let messages = vec![
            "line1".to_string(),
            "line2".to_string(),
            "line3".to_string(),
            "line4".to_string(),
        ];

        sender.send(Command::Write(messages.clone())).await?;

        let command = receiver.recv().await;
        assert!(command.is_some());
        assert!(matches!(command, Some(Command::Write(msgs)) if msgs == messages));

        Ok(())
    }
}
