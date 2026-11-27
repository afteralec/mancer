use crate::proxy::session::{CommandSender, Id};
use tokio::task::JoinHandle;

#[derive(Debug)]
pub struct Session {
    id: Id,
    handle: JoinHandle<()>,
    command_sender: CommandSender,
}

impl Session {
    pub(crate) const fn new(id: Id, handle: JoinHandle<()>, command_sender: CommandSender) -> Self {
        Self {
            id,
            handle,
            command_sender,
        }
    }

    pub(crate) fn explode(self) -> (Id, JoinHandle<()>, CommandSender) {
        (self.id, self.handle, self.command_sender)
    }
}
