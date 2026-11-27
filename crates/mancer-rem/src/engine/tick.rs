use crate::engine::prompt::prompt;
use mancer_common::player::{Action, Message};

pub fn tick(actions: &mut Vec<Action>) -> Vec<Message> {
    let mut messages = Vec::new();

    // TODO: Should pre-process this to prevent repeated actions in the case of multiple actions
    // TODO: by a single player in the span of a single tick. Rate limiting should also mitigate this.
    for action in actions.drain(..) {
        let player_id = action.player_id();
        let action = action.input();
        tracing::debug!("Processing action from player {player_id}: {action}");

        let lines = vec![format!("Right back atcha: {action}")];
        let message = Message::new(player_id, prompt(), false, lines, None);

        messages.push(message);
    }

    messages
}
