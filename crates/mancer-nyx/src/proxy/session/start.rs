use crate::proxy::{
    session::{
        auth::{authenticate, Error as AuthError},
        Command, CommandBroadcastReceiver, CommandReceiver, EndReason, EndedReason, Event,
        EventEmitter, Id, Result,
    },
    stream::{Input, Stream},
};
use mancer_common::{
    assets::{Asset, Assets},
    player,
    player::DisconnectReason,
    NEWLINE,
};
use std::ops::ControlFlow;
use tokio::select;

const QUIT: &str = "quit";
const QUIT_QUICK: &str = "qq";

struct State {
    id: Id,
    player_id: Option<player::Id>,
    username: Option<String>,
}

pub async fn start(
    id: Id,
    assets: Assets,
    mut stream: Stream,
    mut command_receiver: CommandReceiver,
    mut command_broadcast_receiver: CommandBroadcastReceiver,
    event_emitter: EventEmitter,
    smithy: (String, String),
) -> Result<()> {
    let http = reqwest::Client::new();
    let mut state = State {
        id,
        player_id: None,
        username: None,
    };

    let main_menu = assets.get(Asset::MainMenu);
    let username_prompt = assets.get(Asset::UsernamePrompt);
    stream
        .write(&format!("{main_menu}{username_prompt}"))
        .await?;

    loop {
        select! {
            input = stream.read() => {
                if resolve_input(&mut state, &assets, &http, (&smithy.0, &smithy.1), &mut stream, &event_emitter, input).await?.is_break() {
                    break;
                }
            }
            Some(command) = command_receiver.recv() => {
                if resolve_received_command(state.id, state.player_id, &mut stream, &event_emitter, command).await?.is_break() {
                    break;
                }
            }
            Ok(command) = command_broadcast_receiver.recv() => {
                if resolve_received_command(state.id, state.player_id, &mut stream, &event_emitter, command).await?.is_break() {
                    break;
                }
            }
        }
    }

    tracing::info!("Session {} stopped", state.id);
    Ok(())
}

async fn resolve_input(
    state: &mut State,
    assets: &Assets,
    http: &reqwest::Client,
    smithy: (&str, &str),
    stream: &mut Stream,
    event_emitter: &EventEmitter,
    input: Option<Input>,
) -> Result<ControlFlow<()>> {
    let Some(input) = input else {
        emit_connection_lost(state.id, state.player_id, event_emitter).await?;
        return Ok(ControlFlow::Break(()));
    };

    match input {
        Input::Nop => {
            tracing::debug!("Session {} received Nop from stream", state.id);
            Ok(ControlFlow::Continue(()))
        }
        Input::Action(action) => {
            resolve_action(state, assets, http, smithy, stream, event_emitter, &action).await
        }
    }
}

async fn resolve_action(
    state: &mut State,
    assets: &Assets,
    http: &reqwest::Client,
    smithy: (&str, &str),
    stream: &mut Stream,
    event_emitter: &EventEmitter,
    action: &str,
) -> Result<ControlFlow<()>> {
    let Some(authenticated) = state.player_id else {
        if is_quit(action) {
            event_emitter
                .emit(Event::Ended {
                    id: state.id,
                    reason: EndedReason::Quit,
                })
                .await?;
            return Ok(ControlFlow::Break(()));
        }

        tracing::debug!(
            "Session {} authenticating with Action: {action:#?}",
            state.id
        );
        resolve_auth(state, assets, http, smithy, stream, event_emitter, action).await?;
        return Ok(ControlFlow::Continue(()));
    };

    tracing::debug!(
        "Session {} received authenticated Action from stream: {action:#?}",
        state.id
    );
    resolve_authenticated_action((state.id, Some(authenticated)), event_emitter, action).await?;
    Ok(ControlFlow::Continue(()))
}

async fn resolve_auth(
    state: &mut State,
    assets: &Assets,
    http: &reqwest::Client,
    smithy: (&str, &str),
    stream: &mut Stream,
    event_emitter: &EventEmitter,
    action: &str,
) -> Result<()> {
    match authenticate(http, &mut state.username, action, smithy).await {
        Ok(Some(authenticated)) => {
            state.player_id = Some(authenticated);
            state.username.take();
            tracing::info!(
                "Session {} authenticated with player {authenticated}",
                state.id
            );
            event_emitter
                .emit(Event::Authenticated {
                    id: state.id,
                    player_id: authenticated,
                })
                .await?;
        }
        Ok(None) => {
            let passphrase_prompt = assets.get(Asset::PassphrasePrompt);
            stream.write(&passphrase_prompt).await?;
        }
        Err(AuthError::BadCredentials) => {
            tracing::error!("Session {} received AuthError: BadCredentials", state.id);
            state.username.take();
            let username_prompt = assets.get(Asset::UsernamePrompt);
            stream.write(&format!("The username and passphrase you provided couldn't be verified. Please try again.{NEWLINE}{username_prompt}")).await?;
        }
        Err(e) => {
            tracing::error!("Session {} received AuthError: {e:#?}", state.id);
            state.username.take();
            let username_prompt = assets.get(Asset::UsernamePrompt);
            stream
                .write(&format!(
                    "An error occurred. Please try again.{NEWLINE}{username_prompt}"
                ))
                .await?;
        }
    }
    Ok(())
}

async fn resolve_authenticated_action(
    ids: (Id, Option<player::Id>),
    event_emitter: &EventEmitter,
    action: &str,
) -> Result<()> {
    let (id, player_id) = ids;

    if let Some(player_id) = player_id {
        tracing::debug!("Session {id} emitting Action: {action:#?}");
        event_emitter
            .emit(Event::Action {
                id,
                action: player::Action::new(player_id, action),
            })
            .await?;
    } else {
        tracing::error!(
            "Session {id} received authenticated Action: {action:#?} but player_id is None"
        );
    }

    Ok(())
}

async fn resolve_received_command(
    id: Id,
    player_id: Option<player::Id>,
    stream: &mut Stream,
    event_emitter: &EventEmitter,
    command: Command,
) -> Result<ControlFlow<()>> {
    let ControlFlow::Break(reason) = resolve_command(id, stream, command).await else {
        return Ok(ControlFlow::Continue(()));
    };

    event_emitter.emit(event_for(reason, id, player_id)).await?;
    Ok(ControlFlow::Break(()))
}

async fn resolve_command(id: Id, stream: &mut Stream, command: Command) -> ControlFlow<EndReason> {
    match command {
        Command::Stop => {
            tracing::debug!("Session {id} received stop command");
            tracing::info!("Session {id} stopping");
            ControlFlow::Break(EndReason::Stopped)
        }
        Command::Write(lines) => {
            tracing::debug!("Session {id} received write command: {lines:?}");
            let message = lines.join(NEWLINE);
            if let Err(e) = stream.write(&message).await {
                tracing::error!("Session {id} failed to write message: {e:?}");
                ControlFlow::Break(EndReason::WriteError)
            } else {
                ControlFlow::Continue(())
            }
        }
        Command::WriteAndQuit(lines) => {
            tracing::debug!("Session {id} received write and quit command: {lines:?}");
            let message = lines.join(NEWLINE);
            if let Err(e) = stream.write(&message).await {
                tracing::error!("Session {id} failed to write message: {e:?}");
            }
            ControlFlow::Break(EndReason::Quit)
        }
    }
}

async fn emit_connection_lost(
    id: Id,
    player_id: Option<player::Id>,
    event_emitter: &EventEmitter,
) -> Result<()> {
    let Some(player_id) = player_id else {
        event_emitter
            .emit(Event::Ended {
                id,
                reason: EndedReason::Disconnected,
            })
            .await?;
        return Ok(());
    };

    tracing::info!("Session {id} lost its connection");
    event_emitter
        .emit(Event::Disconnected {
            id,
            player_id,
            reason: DisconnectReason::Disconnected,
        })
        .await?;
    Ok(())
}

fn is_quit(action: &str) -> bool {
    action == QUIT || action == QUIT_QUICK
}

const fn event_for(reason: EndReason, id: Id, player_id: Option<player::Id>) -> Event {
    match reason {
        EndReason::Stopped => Event::Ended {
            id,
            reason: EndedReason::Stopped,
        },
        EndReason::Quit => Event::Ended {
            id,
            reason: EndedReason::WriteAndQuit,
        },
        EndReason::WriteError => match player_id {
            Some(player_id) => Event::Disconnected {
                id,
                player_id,
                reason: DisconnectReason::Disconnected,
            },
            None => Event::Ended {
                id,
                reason: EndedReason::WriteError,
            },
        },
    }
}
