use crate::proxy::{
    session::{
        spawn, start, Command, CommandBroadcastReceiver, CommandReceiver, EventEmitter, Id, Session,
    },
    stream::Stream,
};
use derive_more::Display;
use mancer_common::assets::Assets;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display)]
pub enum Error {
    Assets,
    Stream,
    CommandBroadcastReceiver,
    EventEmitter,
    SmithyUrl,
    SmithyToken,
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}

#[derive(Debug)]
pub struct SessionBuilder {
    id: Id,
    command_receiver: CommandReceiver,
    assets: Option<Assets>,
    stream: Option<Stream>,
    command_broadcast_receiver: Option<CommandBroadcastReceiver>,
    event_emitter: Option<EventEmitter>,
    smithy_url: Option<String>,
    smithy_token: Option<String>,
}

impl Default for SessionBuilder {
    fn default() -> Self {
        Self {
            id: Id::new(),
            command_receiver: Command::receiver(),
            assets: None,
            stream: None,
            command_broadcast_receiver: None,
            event_emitter: None,
            smithy_url: None,
            smithy_token: None,
        }
    }
}

impl SessionBuilder {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) const fn assets(mut self, assets: Assets) -> Self {
        self.assets = Some(assets);
        self
    }

    pub(crate) fn stream(mut self, stream: Stream) -> Self {
        self.stream = Some(stream);
        self
    }

    pub(crate) fn command_broadcast_receiver(
        mut self,
        command_broadcast_receiver: CommandBroadcastReceiver,
    ) -> Self {
        self.command_broadcast_receiver = Some(command_broadcast_receiver);
        self
    }

    pub(crate) fn event_emitter(mut self, event_emitter: EventEmitter) -> Self {
        self.event_emitter = Some(event_emitter);
        self
    }

    pub(crate) fn smithy(mut self, smithy_url: String, smithy_token: String) -> Self {
        self.smithy_url = Some(smithy_url);
        self.smithy_token = Some(smithy_token);
        self
    }

    pub(crate) fn start(self) -> Result<Session> {
        let command_sender = self.command_receiver.sender();
        let id = self.id;

        let assets = self.assets.ok_or(Error::Assets)?;
        let stream = self.stream.ok_or(Error::Stream)?;
        let command_receiver = self.command_receiver;
        let command_broadcast_receiver = self
            .command_broadcast_receiver
            .ok_or(Error::CommandBroadcastReceiver)?;
        let event_emitter = self.event_emitter.ok_or(Error::EventEmitter)?;
        let smithy_url = self.smithy_url.ok_or(Error::SmithyUrl)?;
        let smithy_token = self.smithy_token.ok_or(Error::SmithyToken)?;

        let handle = spawn(start(
            id,
            assets,
            stream,
            command_receiver,
            command_broadcast_receiver,
            event_emitter,
            (smithy_url, smithy_token),
        ));

        Ok(Session::new(id, handle, command_sender))
    }
}

pub fn builder() -> SessionBuilder {
    SessionBuilder::new()
}
