use crate::proxy::{
    session::{
        builder, BuilderError, Command, CommandBroadcastReceiver, CommandBroadcastSender,
        CommandError, CommandSender, Event, EventReceiver, Id,
    },
    Session, Stream,
};
use derive_more::{Display, From};
use mancer_common::assets::Assets;
use std::collections::HashMap;
use tokio::{
    task::JoinHandle,
    time::{timeout, Duration},
};

const TAKEN_OVER: &str = "This session has been taken over.";

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Command(CommandError),
    #[from]
    Builder(BuilderError),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Command(e) => Some(e),
            Self::Builder(e) => Some(e),
        }
    }
}

#[derive(Debug)]
pub struct Manager {
    assets: Assets,
    smithy_url: String,
    smithy_token: String,
    sessions: Sessions,
    event_receiver: EventReceiver,
    command_broadcast_sender: CommandBroadcastSender,
    command_broadcast_receiver: CommandBroadcastReceiver,
}

impl Manager {
    pub(crate) fn new(assets: Assets, smithy_url: String, smithy_token: String) -> Self {
        let sessions = Sessions::new();
        let event_receiver = Event::receiver();
        let command_broadcast_receiver = Command::broadcast_receiver();
        let command_broadcast_sender = command_broadcast_receiver.sender();

        Self {
            assets,
            smithy_url,
            smithy_token,
            sessions,
            event_receiver,
            command_broadcast_sender,
            command_broadcast_receiver,
        }
    }

    pub(crate) async fn stop(&mut self) -> Result<()> {
        self.command_broadcast_sender.broadcast(Command::Stop)?;
        self.sessions.stop().await?;
        Ok(())
    }

    pub(crate) async fn process_event(&mut self) -> Option<Event> {
        let event = self.event_receiver.recv().await?;
        tracing::debug!("Session Manager processing event: {event:?}");

        match event {
            Event::Authenticated { id, player_id } => {
                if self.sessions.authenticate(id, player_id).await {
                    Some(Event::Authenticated { id, player_id })
                } else {
                    None
                }
            }
            Event::Ended { id, reason } => {
                tracing::info!("Session {id:?} ended: {reason:?}");
                self.sessions.unregister(id);
                None
            }
            Event::Disconnected {
                id,
                player_id,
                reason,
            } => {
                // A dropped socket is already gone; this cleans up the session.
                // A session that is no longer active must not depart the player.
                if reason == mancer_common::player::DisconnectReason::Disconnected
                    && !self.sessions.unregister(id)
                {
                    return None;
                }
                Some(Event::Disconnected {
                    id,
                    player_id,
                    reason,
                })
            }
            Event::Action { id, action } => {
                if self.sessions.active(id, action.player_id()) {
                    Some(Event::Action { id, action })
                } else {
                    tracing::debug!("Session {id:?} is inactive for this player");
                    None
                }
            }
        }
    }

    pub(crate) fn active_player_ids(&self) -> Vec<mancer_common::player::Id> {
        self.sessions.active_player_ids()
    }

    pub(crate) async fn broadcast(
        &self,
        broadcast: Vec<mancer_common::player::Message>,
    ) -> Result<()> {
        self.sessions.broadcast(broadcast).await
    }

    pub(crate) fn start(&mut self, stream: Stream) -> Result<()> {
        let session = builder()
            .assets(self.assets)
            .smithy(self.smithy_url.clone(), self.smithy_token.clone())
            .stream(stream)
            .command_broadcast_receiver(self.command_broadcast_receiver.resubscribe())
            .event_emitter(self.event_receiver.emitter())
            .start()?;
        self.sessions.register(session);
        Ok(())
    }
}

#[derive(Debug, Default)]
struct Sessions {
    join_handles: JoinHandles,
    command_senders: CommandSenders,
    authenticated_command_senders: CommandSenders,
    id_by_player_id: HashMap<mancer_common::player::Id, Id>,
    player_id_by_id: HashMap<Id, mancer_common::player::Id>,
}

impl Sessions {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    async fn stop(&mut self) -> Result<()> {
        let timeout_duration = Duration::from_secs(10);
        let join_handles: Vec<_> = self.join_handles.drain().collect();

        for (id, mut handle) in join_handles {
            if let Ok(result) = timeout(timeout_duration, &mut handle).await {
                if let Err(e) = result {
                    tracing::warn!("Session {id:?} failed to shut down gracefully: {e:?}");
                }
            } else {
                tracing::warn!("Session {id:?} did not shut down within timeout, aborting");
                handle.abort();
                if let Err(e) = handle.await {
                    tracing::warn!("Session {id:?} failed to abort: {e:?}");
                }
            }
        }

        self.command_senders.clear();
        self.authenticated_command_senders.clear();
        self.id_by_player_id.clear();
        self.player_id_by_id.clear();

        Ok(())
    }

    fn register(&mut self, session: Session) {
        let (id, handle, command_sender) = session.explode();
        self.join_handles.insert(id, handle);
        self.command_senders.insert(id, command_sender);
        tracing::debug!("Registered session {id:?}");
    }

    fn unregister(&mut self, id: Id) -> bool {
        self.join_handles.remove(&id);
        self.command_senders.remove(&id);
        self.authenticated_command_senders.remove(&id);
        let Some(player_id) = self.player_id_by_id.remove(&id) else {
            tracing::debug!("Unregistered session {id:?}");
            return false;
        };
        let current = self.id_by_player_id.get(&player_id) == Some(&id);
        if current {
            self.id_by_player_id.remove(&player_id);
        }
        tracing::debug!("Unregistered session {id:?}");
        current
    }

    fn active_player_ids(&self) -> Vec<mancer_common::player::Id> {
        let mut player_ids: Vec<mancer_common::player::Id> =
            self.id_by_player_id.keys().copied().collect();
        player_ids.sort_unstable();
        player_ids
    }

    fn active(&self, id: Id, player_id: mancer_common::player::Id) -> bool {
        self.id_by_player_id.get(&player_id) == Some(&id)
    }

    async fn authenticate(&mut self, id: Id, player_id: mancer_common::player::Id) -> bool {
        let Some(command_sender) = self.command_senders.remove(&id) else {
            tracing::error!("Session {id:?} authenticated without a registration");
            if let Some(handle) = self.join_handles.remove(&id) {
                handle.abort();
            }
            return false;
        };
        self.close_previous(id, player_id).await;
        self.authenticated_command_senders
            .insert(id, command_sender);
        self.id_by_player_id.insert(player_id, id);
        self.player_id_by_id.insert(id, player_id);
        true
    }

    async fn close_previous(&self, id: Id, player_id: mancer_common::player::Id) {
        let Some(previous) = self.id_by_player_id.get(&player_id).copied() else {
            return;
        };
        if previous == id {
            return;
        }
        let Some(sender) = self.authenticated_command_senders.get(&previous).cloned() else {
            return;
        };
        if let Err(err) = sender
            .send(Command::WriteAndQuit(vec![TAKEN_OVER.to_string()]))
            .await
        {
            tracing::error!("Session {previous:?} takeover failed: {err:#?}");
        }
    }

    async fn broadcast(&self, broadcast: Vec<mancer_common::player::Message>) -> Result<()> {
        for message in broadcast {
            let player_id = message.player_id;
            let session_id = self.id_by_player_id.get(&player_id);
            if let Some(session_id) = session_id {
                let command_sender = self.authenticated_command_senders.get(session_id);
                if let Some(command_sender) = command_sender {
                    let mut lines = message.lines;
                    if !message.no_prompt && !lines.is_empty() {
                        lines.push(message.prompt);
                    }
                    if message.disconnect_reason.is_some() {
                        command_sender.send(Command::WriteAndQuit(lines)).await?;
                    } else {
                        command_sender.send(Command::Write(lines)).await?;
                    }
                } else {
                    tracing::error!("No command sender found for player_id {player_id:?} with session_id {session_id:?}");
                }
            } else {
                tracing::error!("No session found for player_id {player_id:?}");
            }
        }

        Ok(())
    }
}

type JoinHandles = HashMap<Id, JoinHandle<()>>;
type CommandSenders = HashMap<Id, CommandSender>;

#[cfg(test)]
mod tests {
    use super::Sessions;
    use crate::proxy::session::{Command, Id};
    use tracing_test::traced_test;
    use uuid::Uuid;

    fn player_id() -> mancer_common::player::Id {
        mancer_common::player::Id::from(Uuid::now_v7())
    }

    #[tokio::test]
    async fn a_second_login_closes_the_previous_session() {
        let mut sessions = Sessions::new();
        let player_id = player_id();
        let previous = Id::new();
        let current = Id::new();

        let mut previous_commands = Command::receiver();
        sessions
            .command_senders
            .insert(previous, previous_commands.sender());
        assert!(sessions.authenticate(previous, player_id).await);

        let current_commands = Command::receiver();
        sessions
            .command_senders
            .insert(current, current_commands.sender());
        assert!(sessions.authenticate(current, player_id).await);
        assert_eq!(sessions.active_player_ids(), vec![player_id]);

        let command = previous_commands.recv().await;
        assert!(matches!(
            command,
            Some(Command::WriteAndQuit(lines)) if lines == vec![super::TAKEN_OVER.to_string()]
        ));
        assert!(sessions.active(current, player_id));
        assert!(!sessions.active(previous, player_id));

        assert!(!sessions.unregister(previous));
        assert!(sessions.active(current, player_id));

        assert!(sessions.unregister(current));
        assert!(!sessions.active(current, player_id));
    }

    #[tokio::test]
    async fn authentication_without_a_registration_is_refused() {
        let mut sessions = Sessions::default();
        let id = Id::new();
        let player_id = player_id();

        assert!(!sessions.authenticate(id, player_id).await);
        assert!(!sessions.active(id, player_id));
        assert_eq!(sessions.active_player_ids(), []);
    }

    #[tokio::test]
    #[traced_test]
    async fn output_for_a_missing_session_is_an_error() {
        let sessions = Sessions::new();
        let player_id = player_id();
        let message = mancer_common::player::Message::new(
            player_id,
            "> ".to_string(),
            false,
            vec!["hi".to_string()],
            None,
        );

        let sent = sessions.broadcast(vec![message]).await;
        assert!(sent.is_ok(), "broadcast failed: {sent:?}");
        assert!(logs_contain("No session found"));
    }
}
