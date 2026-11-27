use crate::proxy::{
    command::Command, event::Event, listener, message::Message, run, spawn, Error, Proxy, Result,
    DEFAULT_TELNET_PORT, DEFAULT_WEBSOCKET_PORT,
};
use mancer_common::assets::Assets;

#[derive(Debug)]
pub struct Builder {
    assets: Option<Assets>,
}

impl Builder {
    const fn new() -> Self {
        Self { assets: None }
    }

    #[must_use]
    pub(crate) const fn assets(mut self, assets: Assets) -> Self {
        self.assets = Some(assets);
        self
    }

    /// Starts the server with default ports (telnet: 23, websocket: 81).
    ///
    /// # Errors
    ///
    /// Returns an error when assets have not been set.
    pub(crate) fn start(self, smithy_url: String, smithy_token: String) -> Result<Proxy> {
        let assets = self.assets.ok_or(Error::Assets)?;

        let telnet_listener = listener::builder()
            .telnet()
            .port(DEFAULT_TELNET_PORT)
            .listen(assets);
        let websocket_listener = listener::builder()
            .websocket()
            .port(DEFAULT_WEBSOCKET_PORT)
            .listen(assets);

        let command_receiver = Command::receiver();
        let command_sender = command_receiver.sender();
        let event_receiver = Event::receiver();
        let event_emitter = event_receiver.emitter();
        let message_receiver = Message::receiver();
        let message_sender = message_receiver.sender();

        let handle = spawn::spawn(run::run(
            telnet_listener,
            websocket_listener,
            command_receiver,
            message_receiver,
            event_emitter,
            (smithy_url, smithy_token),
            assets,
        ));

        tracing::info!("Proxy starting...");
        Ok(Proxy::new(
            handle,
            command_sender,
            message_sender,
            event_receiver,
        ))
    }
}

pub const fn builder() -> Builder {
    Builder::new()
}
