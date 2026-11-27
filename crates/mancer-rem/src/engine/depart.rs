use crate::engine::{prompt::prompt, state::Players, Event, EventEmitter};
use mancer_common::player::{Action, DisconnectReason, Id, Message};

const QUIT: &str = "quit";
const QUIT_QQ: &str = "qq";

pub fn is_quit(input: &str) -> bool {
    input == QUIT || input == QUIT_QQ
}

pub async fn depart(
    players: &mut Players,
    actions: &mut Vec<Action>,
    player_id: Id,
    reason: DisconnectReason,
    event_emitter: &EventEmitter,
) {
    tracing::debug!("Player {player_id} disconnected: {reason:?}");
    players.remove(player_id);
    actions.retain(|action| action.player_id() != player_id);

    let lines = match reason {
        DisconnectReason::Quit => vec!["Goodbye!".to_string()],
        DisconnectReason::Disconnected => return,
    };

    let message = Message::new(player_id, prompt(), true, lines, Some(reason));
    if let Err(e) = event_emitter.emit(Event::Broadcast(vec![message])).await {
        tracing::error!("Failed to send disconnect broadcast: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::is_quit;

    #[test]
    fn quit_and_qq_are_quit() {
        assert!(is_quit("quit"));
        assert!(is_quit("qq"));
        assert!(!is_quit("look"));
    }
}
