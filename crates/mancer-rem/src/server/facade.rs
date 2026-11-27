use crate::server::{
    BroadcastEmitter, Command, CommandSender, Error, Event, EventReceiver, Result,
};
use tokio::task::JoinHandle;

#[derive(Debug)]
pub struct Server {
    handle: JoinHandle<()>,
    handler_handle: JoinHandle<()>,
    command_sender: CommandSender,
    event_receiver: EventReceiver,
    broadcast_emitter: BroadcastEmitter,
}

impl Server {
    #[must_use]
    pub(crate) const fn new(
        handle: JoinHandle<()>,
        handler_handle: JoinHandle<()>,
        command_sender: CommandSender,
        event_receiver: EventReceiver,
        broadcast_emitter: BroadcastEmitter,
    ) -> Self {
        Self {
            handle,
            handler_handle,
            command_sender,
            event_receiver,
            broadcast_emitter,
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
    /// This function will return any errors returned from
    /// sending the Stop command or joining the handles.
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

    /// Sends a broadcast to subscribed clients.
    ///
    /// This function transmits a player broadcast to subscribed clients,
    /// the main client being the front end proxies.
    ///
    /// # Arguments
    ///
    /// * `broadcast` - The player broadcast to be sent
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the broadcast was sent successfully.
    ///
    /// # Errors
    ///
    /// This function will return any error returned from sending the broadcast
    /// via the broadcast transmitter.
    pub(crate) fn send_broadcast(
        &self,
        broadcast: Vec<mancer_common::player::Message>,
    ) -> Result<()> {
        tracing::debug!("Server sending broadcast: {broadcast:?}");
        self.broadcast_emitter.emit(broadcast.into())?;
        Ok(())
    }

    /// Receives an event from the server.
    ///
    /// # Returns
    ///
    /// Returns `Some(Event)` if an event was received, `None` if the channel is closed.
    pub(crate) async fn recv_event(&mut self) -> Option<Event> {
        self.event_receiver.recv().await
    }

    /// Receives an event already queued on the server channel.
    ///
    /// # Returns
    ///
    /// Returns `Some(Event)` when an event is waiting, `None` when the channel is empty or closed.
    pub(crate) fn try_recv_event(&mut self) -> Option<Event> {
        self.event_receiver.try_recv()
    }
}
