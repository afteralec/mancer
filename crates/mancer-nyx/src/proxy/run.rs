use crate::proxy::{
    command::{Command, CommandReceiver},
    error::Result,
    event::{Event, EventEmitter},
    message::{Message, MessageReceiver},
    session::Manager as SessionManager,
    Listener, ListenerEvent, SessionEvent,
};
use mancer_common::assets::Assets;
use tokio::select;

pub async fn run(
    mut telnet_listener: Listener,
    mut websocket_listener: Listener,
    mut command_receiver: CommandReceiver,
    mut message_receiver: MessageReceiver,
    event_emitter: EventEmitter,
    smithy: (String, String),
    assets: Assets,
) -> Result<()> {
    let (smithy_url, smithy_token) = smithy;
    let mut session_manager = SessionManager::new(assets, smithy_url, smithy_token);

    loop {
        select! {
            command = command_receiver.recv() => {
                if let Some(command) = command {
                    match command {
                        Command::Stop => {
                            telnet_listener.stop().await?;
                            websocket_listener.stop().await?;
                            session_manager.stop().await?;
                            break;
                        }
                        Command::ResyncSessions => {
                            event_emitter
                                .emit(Event::Sessions(session_manager.active_player_ids()))
                                .await?;
                        }
                    }
                }
            }
            message = message_receiver.recv() => {
                if let Some(message) = message {
                    resolve_message(&session_manager, message).await?;
                }
            }
            listener_event = recv_listener_event(&mut telnet_listener, &mut websocket_listener) => {
                if let Some(listener_event) = listener_event {
                    resolve_listener_event(&mut session_manager, listener_event)?;
                }
            }
            event = session_manager.process_event() => {
                if let Some(event) = event {
                    resolve_session_event(&event_emitter, event).await?;
                }
            }
        }
    }

    event_emitter.emit(Event::Stopped).await?;
    Ok(())
}

async fn resolve_message(session_manager: &SessionManager, message: Message) -> Result<()> {
    match message {
        Message::Broadcast(broadcast) => {
            session_manager.broadcast(broadcast).await?;
        }
    }
    Ok(())
}

fn resolve_listener_event(
    session_manager: &mut SessionManager,
    listener_event: ListenerEvent,
) -> Result<()> {
    match listener_event {
        ListenerEvent::Accepted {
            protocol,
            addr,
            stream,
        } => {
            tracing::info!("Creating session for {protocol:?} connection from {addr}");
            session_manager.start(*stream)?;
        }
        ListenerEvent::Shutdown { protocol, addr } => {
            tracing::debug!("Listener shutdown event: {protocol:?} at {addr}");
        }
    }
    Ok(())
}

async fn resolve_session_event(event_emitter: &EventEmitter, event: SessionEvent) -> Result<()> {
    tracing::debug!("Session Manager yielded processed event: {event:?}");
    match event {
        SessionEvent::Authenticated { player_id, .. } => {
            event_emitter.emit(Event::NewPlayer(player_id)).await?;
        }
        SessionEvent::Action { action, .. } => {
            event_emitter.emit(Event::Action(action)).await?;
        }
        SessionEvent::Disconnected {
            player_id, reason, ..
        } => {
            event_emitter
                .emit(Event::Disconnected { player_id, reason })
                .await?;
        }
        SessionEvent::Ended { .. } => {}
    }
    Ok(())
}

async fn recv_listener_event(
    telnet_listener: &mut Listener,
    websocket_listener: &mut Listener,
) -> Option<ListenerEvent> {
    select! {
        listener_event = telnet_listener.recv_event() => {
            listener_event
        }
        listener_event = websocket_listener.recv_event() => {
            listener_event
        }
    }
}
