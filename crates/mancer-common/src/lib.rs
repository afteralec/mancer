use std::pin::Pin;
use tokio_stream::Stream;
use tonic::Status;

/// Shared type for a gRPC response stream.
pub type TokioStream<T> = Pin<Box<dyn Stream<Item = std::result::Result<T, Status>> + Send>>;

/// Carriage return and line feed used by Telnet clients.
pub const NEWLINE: &str = "\r\n";

pub mod assets;

pub use assets::Assets;
pub mod env;
pub mod pb;
pub mod player;
pub mod retry;

impl From<player::Action> for pb::Action {
    fn from(action: player::Action) -> Self {
        Self {
            player_id: action.player_id().to_string(),
            input: action.input().to_string(),
        }
    }
}

impl From<Vec<player::Message>> for pb::Broadcast {
    fn from(messages: Vec<player::Message>) -> Self {
        Self {
            messages: messages.into_iter().map(Into::into).collect(),
        }
    }
}

impl TryFrom<pb::Broadcast> for Vec<player::Message> {
    type Error = player::MessageError;

    fn try_from(broadcast: pb::Broadcast) -> Result<Self, Self::Error> {
        let mut messages = Self::with_capacity(broadcast.messages.len());
        for message in broadcast.messages {
            messages.push(player::Message::try_from(message)?);
        }
        Ok(messages)
    }
}

impl From<player::Message> for pb::PlayerMessage {
    fn from(message: player::Message) -> Self {
        Self {
            player_id: message.player_id.to_string(),
            prompt: message.prompt,
            no_prompt: message.no_prompt,
            lines: message.lines,
            disconnect_reason: message.disconnect_reason.map_or(0, i32::from),
        }
    }
}

impl TryFrom<pb::PlayerMessage> for player::Message {
    type Error = player::MessageError;

    fn try_from(message: pb::PlayerMessage) -> Result<Self, Self::Error> {
        let player_id = player::Id::try_from(message.player_id.as_str())?;
        let disconnect_reason =
            if message.disconnect_reason == i32::from(pb::DisconnectReason::Unspecified) {
                None
            } else {
                Some(player::DisconnectReason::try_from(
                    message.disconnect_reason,
                )?)
            };
        Ok(Self {
            player_id,
            prompt: message.prompt,
            no_prompt: message.no_prompt,
            lines: message.lines,
            disconnect_reason,
        })
    }
}
