use super::{disconnect, DisconnectReason, Id};
use derive_more::{Display, From};

#[derive(Debug, Display, From)]
pub enum Error {
    #[display("{_0}")]
    #[from]
    Id(uuid::Error),
    #[display("{_0}")]
    #[from]
    Disconnect(disconnect::Error),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Id(err) => Some(err),
            Self::Disconnect(err) => Some(err),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub player_id: Id,
    pub prompt: String,
    pub no_prompt: bool,
    pub lines: Vec<String>,
    pub disconnect_reason: Option<DisconnectReason>,
}

impl Message {
    #[must_use]
    pub const fn new(
        player_id: Id,
        prompt: String,
        no_prompt: bool,
        lines: Vec<String>,
        disconnect_reason: Option<DisconnectReason>,
    ) -> Self {
        Self {
            player_id,
            prompt,
            no_prompt,
            lines,
            disconnect_reason,
        }
    }

    #[must_use]
    pub fn single_line(
        player_id: Id,
        prompt: String,
        no_prompt: bool,
        line: String,
        disconnect_reason: Option<DisconnectReason>,
    ) -> Self {
        Self {
            player_id,
            prompt,
            no_prompt,
            lines: vec![line],
            disconnect_reason,
        }
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    const TEST_PROMPT: &str = "> ";

    fn player_id() -> Id {
        Id::from(Uuid::now_v7())
    }

    #[test]
    fn test_message_creation() {
        let player_id = player_id();
        let lines = vec!["line1".to_string(), "line2".to_string()];
        let message = Message::new(
            player_id,
            TEST_PROMPT.to_string(),
            false,
            lines.clone(),
            None,
        );

        assert_eq!(message.player_id, player_id);
        assert_eq!(message.lines, lines);
        assert!(!message.is_empty());
    }

    #[test]
    fn test_message_single_line() {
        let player_id = player_id();
        let message = Message::single_line(
            player_id,
            TEST_PROMPT.to_string(),
            false,
            "single line".to_string(),
            None,
        );

        assert_eq!(message.player_id, player_id);
        assert_eq!(message.prompt, TEST_PROMPT.to_string());
        assert_eq!(message.lines, vec!["single line".to_string()]);
        assert!(!message.is_empty());
    }

    #[test]
    fn test_message_empty() {
        let player_id = player_id();
        let message = Message::new(player_id, TEST_PROMPT.to_string(), false, vec![], None);

        assert!(message.is_empty());
    }
}
