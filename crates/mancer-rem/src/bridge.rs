use crate::{engine, server, Command, CommandReceiver, CommandSender, Result};
use engine::{Engine, Event as EngineEvent};
use mancer_common::{pb::client::Nyx, player};
use server::{Event as ServerEvent, Server};
use std::{ops::ControlFlow, time::Duration};
use tokio::{select, task::JoinHandle, time::timeout};

const HOLD_PLEASE_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug)]
pub struct Bridge {
    handle: JoinHandle<()>,
    command_sender: CommandSender,
}

impl Bridge {
    pub(crate) const fn new(handle: JoinHandle<()>, command_sender: CommandSender) -> Self {
        Self {
            handle,
            command_sender,
        }
    }

    pub(crate) async fn stop(self) -> Result<()> {
        self.command_sender.send(Command::Stop).await?;
        self.handle.await?;
        Ok(())
    }
}

pub async fn bridge(
    mut command_receiver: CommandReceiver,
    mut engine: Engine,
    mut server: Server,
) -> Result<()> {
    let mut nyx = None;
    loop {
        select! {
            Some(Command::Stop) = command_receiver.recv() => {
                tracing::debug!("REM bridge received stop command");
                break;
            }
            Some(event) = engine.recv_event() => {
                if resolve_engine_event(&server, event).is_break() {
                    break;
                }
            }
            Some(event) = server.recv_event() => {
                tracing::debug!("REM bridge received server event: {event:?}");
                if resolve_server_event(&engine, event).await.is_break() {
                    break;
                }
            }
        }
    }

    stop(&mut engine, &mut server, &mut nyx).await;
    engine.stop().await?;
    server.stop().await?;
    tracing::info!("REM bridge stopped");

    Ok(())
}

fn resolve_engine_event(server: &Server, event: EngineEvent) -> ControlFlow<()> {
    match event {
        EngineEvent::Stopped => {
            // TODO: Handle the connected REM engine stopping -
            // TODO: I'm fairly certain this is unrecoverable
            tracing::info!("REM bridge received engine stopped event");
        }
        EngineEvent::Broadcast(broadcast) => {
            tracing::debug!("REM bridge received broadcast: {broadcast:?}");
            if let Err(err) = server.send_broadcast(broadcast) {
                tracing::error!("{err:#?}");
                return ControlFlow::Break(());
            }
        }
    }
    ControlFlow::Continue(())
}

async fn resolve_server_event(engine: &Engine, event: ServerEvent) -> ControlFlow<()> {
    match event {
        ServerEvent::NewPlayer(player_id) => {
            tracing::debug!("REM bridge received new player: {player_id}");
            if let Err(err) = engine.new_player(player_id).await {
                tracing::error!("{err:#?}");
                return ControlFlow::Break(());
            }
        }
        ServerEvent::Disconnected { player_id, reason } => {
            tracing::debug!("REM bridge received disconnect for {player_id:?}: {reason:?}");
            if let Err(err) = engine.disconnect(player_id, reason).await {
                tracing::error!("{err:#?}");
                return ControlFlow::Break(());
            }
        }
        ServerEvent::Holding => {
            tracing::info!("nyx holding");
        }
        ServerEvent::Sessions(player_ids) => {
            tracing::debug!("REM bridge received sessions: {player_ids:?}");
            if let Err(err) = engine.sessions(player_ids).await {
                tracing::error!("{err:#?}");
                return ControlFlow::Break(());
            }
        }
        ServerEvent::Action(action) => {
            let player_id = match player::Id::try_from(action.player_id.as_str()) {
                Ok(player_id) => player_id,
                Err(err) => {
                    tracing::debug!("REM bridge ignored action: {err}");
                    return ControlFlow::Continue(());
                }
            };
            let action = player::Action::new(player_id, &action.input);
            tracing::debug!("REM bridge received action: {action:?}");
            if let Err(err) = engine.send_action(action).await {
                tracing::error!("{err:#?}");
                return ControlFlow::Break(());
            }
        }
    }
    ControlFlow::Continue(())
}

async fn stop(engine: &mut Engine, server: &mut Server, nyx: &mut Option<Nyx>) {
    if hold_please(nyx).await
        && timeout(HOLD_PLEASE_TIMEOUT, until_holding(engine, server))
            .await
            .is_err()
    {
        tracing::error!("hold please timed out");
    }
    while let Some(event) = server.try_recv_event() {
        tracing::debug!("REM bridge received server event: {event:?}");
        if matches!(event, ServerEvent::Holding) {
            tracing::info!("nyx holding");
            break;
        }
        if resolve_server_event(engine, event).await.is_break() {
            break;
        }
    }
}

async fn until_holding(engine: &mut Engine, server: &mut Server) {
    loop {
        select! {
            Some(event) = server.recv_event() => {
                tracing::debug!("REM bridge received server event: {event:?}");
                if matches!(event, ServerEvent::Holding) {
                    tracing::info!("nyx holding");
                    return;
                }
                if resolve_server_event(engine, event).await.is_break() {
                    return;
                }
            }
            Some(event) = engine.recv_event() => {
                if resolve_engine_event(server, event).is_break() {
                    return;
                }
            }
        }
    }
}

async fn hold_please(nyx: &mut Option<Nyx>) -> bool {
    if nyx.is_none() {
        let url = mancer_common::env::get("NYX_GRPC_URL", "http://nyx:50051");
        match Nyx::connect(&url).await {
            Ok(connected) => drop(nyx.replace(connected)),
            Err(err) => {
                tracing::error!("hold please: {err:#?}");
                return false;
            }
        }
    }
    let Some(nyx) = nyx.as_mut() else {
        return false;
    };
    match nyx.hold().await {
        Ok(_) => {
            tracing::debug!("hold requested");
            true
        }
        Err(err) => {
            tracing::error!("hold please: {err:#?}");
            false
        }
    }
}
