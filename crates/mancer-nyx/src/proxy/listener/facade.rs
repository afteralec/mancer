use super::{Command, CommandSender, Event, EventReceiver, Protocol, Result};
use std::net::SocketAddr;
use tokio::{select, task::JoinHandle, time};

#[derive(Debug)]
pub struct Listener {
    protocol: Protocol,
    addr: SocketAddr,
    handle: JoinHandle<()>,
    command_sender: CommandSender,
    event_receiver: EventReceiver,
}

impl Listener {
    pub(crate) const fn new(
        protocol: Protocol,
        addr: SocketAddr,
        handle: JoinHandle<()>,
        command_sender: CommandSender,
        event_receiver: EventReceiver,
    ) -> Self {
        Self {
            protocol,
            addr,
            handle,
            command_sender,
            event_receiver,
        }
    }

    pub(crate) async fn send_command(&self, command: Command) -> Result<()> {
        self.command_sender.send(command).await?;
        Ok(())
    }

    pub(crate) async fn recv_event(&mut self) -> Option<Event> {
        self.event_receiver.recv().await
    }

    pub(crate) async fn stop(mut self) -> Result<()> {
        let protocol = self.protocol;
        let addr = self.addr;
        self.send_command(Command::Stop).await?;

        let timeout_duration = time::Duration::from_secs(60);
        select! {
            result = &mut self.handle => {
                if let Err(e) = result {
                    tracing::warn!("{protocol:?} listener at {addr} failed to stop gracefully: {e:?}");
                }
            }
            () = time::sleep(timeout_duration) => {
                tracing::warn!("{protocol:?} listener at {addr} did not stop within timeout, aborting");
                self.handle.abort();
                if let Err(e) = self.handle.await {
                    tracing::warn!("{protocol:?} listener at {addr} failed to abort: {e:?}");
                }
            }
        }

        Ok(())
    }
}
