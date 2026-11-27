use crate::engine::{prompt::prompt, Event, EventEmitter};
use mancer_common::player::{Id, Message};

pub async fn arrive(player_id: Id, event_emitter: &EventEmitter) {
    let lines = vec!["Welcome to the Rem engine.".to_string()];
    let message = Message::new(player_id, prompt(), false, lines, None);
    if let Err(e) = event_emitter.emit(Event::Broadcast(vec![message])).await {
        tracing::error!("Failed to send welcome broadcast: {e}");
    }
}
