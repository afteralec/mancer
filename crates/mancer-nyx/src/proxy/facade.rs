use crate::proxy::{
    command::{Command, CommandSender},
    error::Result,
    event::{Event, EventReceiver},
    message::{Message, MessageSender},
};
use tokio::task::JoinHandle;

#[derive(Debug)]
pub struct Proxy {
    handle: JoinHandle<()>,
    command_sender: CommandSender,
    message_sender: MessageSender,
    event_receiver: EventReceiver,
}

impl Proxy {
    #[must_use]
    pub(crate) const fn new(
        handle: JoinHandle<()>,
        command_sender: CommandSender,
        message_sender: MessageSender,
        event_receiver: EventReceiver,
    ) -> Self {
        Self {
            handle,
            command_sender,
            message_sender,
            event_receiver,
        }
    }

    /// Receives the next event from the server
    ///
    /// Returns `None` if there is no event to receive
    pub(crate) async fn recv_event(&mut self) -> Option<Event> {
        self.event_receiver.recv().await
    }

    /// Sends a broadcast to the proxy server
    ///
    /// # Arguments
    ///
    /// * `broadcast` - The broadcast to send
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the broadcast was sent successfully.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - The message sender fails to send the message
    pub(crate) async fn send_broadcast(
        &self,
        broadcast: Vec<mancer_common::player::Message>,
    ) -> Result<()> {
        self.send_message(Message::Broadcast(broadcast)).await
    }

    /// Sends a message to the proxy server
    ///
    /// # Arguments
    ///
    /// * `message` - The message to send
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the message was sent successfully.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - The message sender fails to send the message
    pub(crate) async fn send_message(&self, message: Message) -> Result<()> {
        self.message_sender.send(message).await?;
        Ok(())
    }

    /// Asks the session manager for the active player ids.
    ///
    /// The ids come back as `Event::Sessions`.
    ///
    /// # Errors
    ///
    /// Returns an error when the proxy has stopped.
    pub(crate) async fn resync_sessions(&self) -> Result<()> {
        self.command_sender.send(Command::ResyncSessions).await?;
        Ok(())
    }

    /// Stops the proxy server
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the server was stopped successfully.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - The command sender fails to send the stop command
    /// - The server's handle fails to join or returns an error
    pub(crate) async fn stop(self) -> Result<()> {
        self.command_sender.send(Command::Stop).await?;
        self.handle.await?;
        Ok(())
    }
}
