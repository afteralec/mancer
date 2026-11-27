use super::{Event, EventReceiver, Result, Signal, SignalSender};
use tokio::task::JoinHandle;

#[derive(Debug)]
pub struct Engine {
    handle: JoinHandle<()>,
    signal_sender: SignalSender,
    event_receiver: EventReceiver,
}

// TODO: Impl Drop for this and other facades that maintain handles?
impl Engine {
    #[must_use]
    pub(crate) const fn new(
        handle: JoinHandle<()>,
        signal_sender: SignalSender,
        event_receiver: EventReceiver,
    ) -> Self {
        Self {
            handle,
            signal_sender,
            event_receiver,
        }
    }

    /// Stops the engine and shuts down all associated resources.
    ///
    /// This function gracefully terminates the engine, ensuring that all
    /// ongoing operations are properly cleaned up before shutdown.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the server was stopped successfully.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - The server is not in a valid state to receive signals
    /// - The underlying communication channel fails
    /// - The server is overloaded and cannot process the signal
    pub(crate) async fn stop(self) -> Result<()> {
        self.signal_sender.send(Signal::Stop).await?;
        self.handle.await.map_err(std::io::Error::other)?;
        Ok(())
    }

    /// Receives the next event from the engine
    ///
    /// Returns a Result over any emitted Engine Event
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - The event receiver fails to receive an event
    pub(crate) async fn recv_event(&mut self) -> Option<Event> {
        self.event_receiver.recv().await
    }

    /// Sends a new player to the engine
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
    /// This function will return an error if the signal sender
    /// fails to send the new player
    pub(crate) async fn new_player(&self, player_id: mancer_common::player::Id) -> Result<()> {
        self.signal_sender
            .send(Signal::NewPlayer(player_id))
            .await?;
        Ok(())
    }

    /// Replaces the connected player set.
    ///
    /// The install does not send a welcome.
    ///
    /// # Errors
    ///
    /// Returns an error when the signal sender fails.
    pub(crate) async fn sessions(&self, player_ids: Vec<mancer_common::player::Id>) -> Result<()> {
        self.signal_sender
            .send(Signal::Sessions(player_ids))
            .await?;
        Ok(())
    }

    /// Sends an action to the engine
    ///
    /// # Arguments
    ///
    /// * `action` - The fully qualified player action to send
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the action was sent successfully.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - The action sender fails to send the action
    pub(crate) async fn send_action(&self, action: mancer_common::player::Action) -> Result<()> {
        self.signal_sender.send(Signal::Action(action)).await?;
        Ok(())
    }

    /// Drops a registered player for the given reason.
    ///
    /// Quit still produces a closing broadcast. A link drop does not: the frontend
    /// socket is already gone.
    ///
    /// # Errors
    ///
    /// This function will return an error if the signal sender fails to send.
    pub(crate) async fn disconnect(
        &self,
        player_id: mancer_common::player::Id,
        reason: mancer_common::player::DisconnectReason,
    ) -> Result<()> {
        self.signal_sender
            .send(Signal::Disconnected { player_id, reason })
            .await?;
        Ok(())
    }
}
