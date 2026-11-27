use crate::server::{Command, CommandSender, Error, Event, EventReceiver, Result};
use tokio::task::JoinHandle;

#[derive(Debug)]
pub struct Server {
    handle: JoinHandle<()>,
    handler_handle: JoinHandle<()>,
    command_sender: CommandSender,
    event_receiver: EventReceiver,
}

impl Server {
    #[must_use]
    pub(crate) const fn new(
        handle: JoinHandle<()>,
        handler_handle: JoinHandle<()>,
        command_sender: CommandSender,
        event_receiver: EventReceiver,
    ) -> Self {
        Self {
            handle,
            handler_handle,
            command_sender,
            event_receiver,
        }
    }

    /// Stops the server and shuts down all associated resources.
    ///
    /// This function gracefully terminates the server, ensuring that all
    /// ongoing operations are properly cleaned up before shutdown.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the server was stopped successfully.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - The server shutdown process encounters an error
    /// - Any underlying resources fail to clean up properly
    /// - The server is already in a stopped state
    pub(crate) async fn stop(self) -> Result<()> {
        tracing::debug!("Server received stop command");
        self.command_sender
            .send(Command::Stop)
            .await
            .map_err(Error::from)?;
        self.handle.await.map_err(Error::from)?;
        self.handler_handle.await.map_err(Error::from)?;

        Ok(())
    }

    /// Sends a new player to all subscribed clients.
    ///
    /// This function notifies subscribed clients of a new player
    /// authenticated with the system.
    ///
    /// # Arguments
    ///
    /// * `player_id` - The ID of the new player
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the new player was sent successfully.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - The server is not in a valid state to receive new players
    /// - The player ID is invalid or malformed
    /// - The underlying communication channel fails
    /// - The server is overloaded and cannot process the new player
    pub(crate) async fn new_player(&self, player_id: mancer_common::player::Id) -> Result<()> {
        self.command_sender
            .send(Command::NewPlayer(player_id))
            .await?;
        Ok(())
    }

    /// Tells the handler to call Rem's `Disconnected` unary.
    ///
    /// # Errors
    ///
    /// Returns an error when the handler has stopped.
    pub(crate) async fn disconnected(
        &self,
        player_id: mancer_common::player::Id,
        reason: mancer_common::player::DisconnectReason,
    ) -> Result<()> {
        self.command_sender
            .send(Command::Disconnected { player_id, reason })
            .await?;
        Ok(())
    }

    /// Sends an action to subscribed clients.
    ///
    /// This function transmits a player action to subscribed clients,
    /// the main client being the REM engine.
    ///
    /// # Arguments
    ///
    /// * `action` - The player action to be sent and executed
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the action was sent successfully.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - The server is not in a valid state to receive actions
    /// - The action format is invalid or malformed
    /// - The underlying communication channel fails
    /// - The server is overloaded and cannot process the action
    pub(crate) async fn send_action(&self, action: mancer_common::pb::Action) -> Result<()> {
        self.command_sender.send(Command::Action(action)).await?;
        Ok(())
    }

    /// Tells the handler to call Rem's `Holding` unary.
    ///
    /// # Errors
    ///
    /// Returns an error when the handler has stopped.
    pub(crate) async fn holding(&self) -> Result<()> {
        self.command_sender.send(Command::Holding).await?;
        Ok(())
    }

    /// Tells the handler to call Rem's `Sessions` unary.
    ///
    /// # Errors
    ///
    /// Returns an error when the handler has stopped.
    pub(crate) async fn sessions(&self, player_ids: Vec<mancer_common::player::Id>) -> Result<()> {
        self.command_sender
            .send(Command::Sessions(player_ids))
            .await?;
        Ok(())
    }

    /// Receives an event from the `Event` channel.
    ///
    /// # Returns
    ///
    /// Returns `Some(Event)` if an event was received.
    /// Returns `None` if the channel is closed.
    ///
    /// # Errors
    ///
    /// This function will return an error if the `Event` channel is closed.
    pub(crate) async fn recv_event(&mut self) -> Option<Event> {
        self.event_receiver.recv().await
    }
}
