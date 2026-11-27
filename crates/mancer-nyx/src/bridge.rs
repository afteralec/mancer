use crate::{proxy, server, Command, CommandReceiver, CommandSender, Result};
use proxy::Proxy;
use server::{Event as ServerEvent, Server};
use std::{
    collections::{HashMap, VecDeque},
    ops::ControlFlow,
    time::{Duration, Instant},
};
use tokio::{select, task::JoinHandle};

type Queue = HashMap<mancer_common::player::Id, VecDeque<proxy::Event>>;

struct Hold {
    since: Instant,
}

impl Hold {
    fn new() -> Self {
        Self {
            since: Instant::now(),
        }
    }

    fn elapsed(&self) -> Duration {
        self.since.elapsed()
    }
}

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
    mut proxy: Proxy,
    mut server: Server,
) -> Result<()> {
    let mut hold = Some(Hold::new());
    let mut queue = Queue::new();
    loop {
        select! {
            Some(command) = command_receiver.recv() => {
                if resolve_command(&command).is_break() {
                    break;
                }
            }
            Some(event) = proxy.recv_event() => {
                if resolve_proxy_event(&server, hold.as_ref(), &mut queue, event).await?.is_break() {
                    break;
                }
            }
            Some(event) = server.recv_event() => {
                tracing::debug!("Nyx bridge received server event: {event:?}");
                match resolve_server_event(&proxy, &server, &mut queue, hold, event).await? {
                    ControlFlow::Continue(next) => hold = next,
                    ControlFlow::Break(()) => break,
                }
            }
        }
    }

    proxy.stop().await?;
    server.stop().await?;
    tracing::info!("Nyx bridge stopped");

    Ok(())
}

fn resolve_command(command: &Command) -> ControlFlow<()> {
    match command {
        Command::Stop => {
            tracing::debug!("Nyx bridge received stop command");
            ControlFlow::Break(())
        }
    }
}

async fn resolve_proxy_event(
    server: &Server,
    hold: Option<&Hold>,
    queue: &mut Queue,
    event: proxy::Event,
) -> Result<ControlFlow<()>> {
    let event = match event {
        proxy::Event::Sessions(player_ids) => {
            tracing::debug!("Nyx bridge received sessions: {player_ids:?}");
            server.sessions(player_ids).await?;
            return Ok(ControlFlow::Continue(()));
        }
        event => event,
    };

    match &event {
        proxy::Event::NewPlayer(player_id) => {
            tracing::debug!("Nyx bridge received new player: {player_id}");
        }
        proxy::Event::Action(action) => {
            tracing::debug!("Nyx bridge received action: {action:?}");
        }
        proxy::Event::Disconnected { player_id, reason } => {
            tracing::debug!("Nyx bridge received disconnect for {player_id:?}: {reason:?}");
        }
        proxy::Event::Stopped => {
            tracing::debug!("Nyx bridge received Proxy stopped event");
        }
        proxy::Event::Sessions(_) => {}
    }

    if hold.is_some() {
        enqueue(queue, event);
        return Ok(ControlFlow::Continue(()));
    }
    if !queue.is_empty() {
        tracing::debug!("Nyx bridge releasing held events");
        release(queue, server).await?;
    }
    send(server, event).await?;
    Ok(ControlFlow::Continue(()))
}

async fn resolve_server_event(
    proxy: &Proxy,
    server: &Server,
    queue: &mut Queue,
    hold: Option<Hold>,
    event: ServerEvent,
) -> Result<ControlFlow<(), Option<Hold>>> {
    match event {
        ServerEvent::Broadcast(broadcast) => {
            tracing::debug!("Nyx bridge received broadcast: {broadcast:?}");
            let broadcast = match Vec::<mancer_common::player::Message>::try_from(broadcast) {
                Ok(broadcast) => broadcast,
                Err(err) => {
                    tracing::debug!("Nyx bridge ignored broadcast: {err}");
                    return Ok(ControlFlow::Continue(hold));
                }
            };
            proxy.send_broadcast(broadcast).await?;
            Ok(ControlFlow::Continue(hold))
        }
        ServerEvent::HoldPlease => {
            let current = hold.unwrap_or_else(Hold::new);
            tracing::debug!("Nyx bridge holding for {:?}", current.elapsed());
            if let Err(err) = server.holding().await {
                tracing::error!("holding: {err:#?}");
            }
            Ok(ControlFlow::Continue(Some(current)))
        }
        ServerEvent::ReleaseHold => {
            if let Some(current) = hold {
                tracing::debug!("Nyx bridge releasing hold after {:?}", current.elapsed());
            }
            release(queue, server).await?;
            Ok(ControlFlow::Continue(None))
        }
        ServerEvent::ResyncSessions => {
            tracing::debug!("Nyx bridge received resync sessions");
            if let Err(err) = proxy.resync_sessions().await {
                tracing::error!("resync sessions: {err:#?}");
            }
            Ok(ControlFlow::Continue(hold))
        }
    }
}

async fn send(server: &Server, event: proxy::Event) -> Result<()> {
    match event {
        proxy::Event::NewPlayer(player_id) => server.new_player(player_id).await?,
        proxy::Event::Action(action) => server.send_action(action.into()).await?,
        proxy::Event::Disconnected { player_id, reason } => {
            server.disconnected(player_id, reason).await?;
        }
        proxy::Event::Stopped | proxy::Event::Sessions(_) => {}
    }
    Ok(())
}

fn enqueue(queue: &mut Queue, event: proxy::Event) -> Option<mancer_common::player::Id> {
    let player_id = match &event {
        proxy::Event::Disconnected { player_id, .. } | proxy::Event::NewPlayer(player_id) => {
            *player_id
        }
        proxy::Event::Action(action) => action.player_id(),
        proxy::Event::Sessions(_) | proxy::Event::Stopped => return None,
    };
    queue.entry(player_id).or_default().push_back(event);
    Some(player_id)
}

fn dequeue(queue: &mut Queue, player_id: mancer_common::player::Id) -> Option<proxy::Event> {
    let event = {
        let queued = queue.get_mut(&player_id)?;
        let event = queued.pop_front()?;
        if !queued.is_empty() {
            return Some(event);
        }
        event
    };
    queue.remove(&player_id);
    Some(event)
}

async fn release(queue: &mut Queue, server: &Server) -> Result<()> {
    let player_ids: Vec<_> = queue.keys().copied().collect();
    for player_id in player_ids {
        while let Some(event) = dequeue(queue, player_id) {
            send(server, event).await?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{dequeue, enqueue, Queue};
    use crate::proxy::Event;
    use mancer_common::player::{Action, DisconnectReason};

    fn player_id() -> mancer_common::player::Id {
        mancer_common::player::Id::from(uuid::Uuid::now_v7())
    }

    #[test]
    fn test_disconnect_stays_ahead_of_a_later_login() {
        let mut queue = Queue::new();
        let player_id = player_id();

        enqueue(
            &mut queue,
            Event::Disconnected {
                player_id,
                reason: DisconnectReason::Disconnected,
            },
        );
        enqueue(&mut queue, Event::NewPlayer(player_id));
        enqueue(&mut queue, Event::Action(Action::new(player_id, "look")));

        assert!(matches!(
            dequeue(&mut queue, player_id),
            Some(Event::Disconnected {
                reason: DisconnectReason::Disconnected,
                ..
            })
        ));
        assert!(matches!(
            dequeue(&mut queue, player_id),
            Some(Event::NewPlayer(_))
        ));
        assert!(matches!(
            dequeue(&mut queue, player_id),
            Some(Event::Action(_))
        ));
        assert!(dequeue(&mut queue, player_id).is_none());
    }

    #[test]
    fn test_players_keep_separate_queues() {
        let mut queue = Queue::new();
        let first = player_id();
        let second = player_id();

        enqueue(&mut queue, Event::NewPlayer(first));
        enqueue(
            &mut queue,
            Event::Disconnected {
                player_id: second,
                reason: DisconnectReason::Quit,
            },
        );
        enqueue(
            &mut queue,
            Event::Disconnected {
                player_id: first,
                reason: DisconnectReason::Quit,
            },
        );

        assert!(matches!(
            dequeue(&mut queue, first),
            Some(Event::NewPlayer(player_id)) if player_id == first
        ));
        assert!(matches!(
            dequeue(&mut queue, second),
            Some(Event::Disconnected {
                player_id,
                reason: DisconnectReason::Quit,
            }) if player_id == second
        ));
        assert!(matches!(
            dequeue(&mut queue, first),
            Some(Event::Disconnected {
                reason: DisconnectReason::Quit,
                ..
            })
        ));
        assert!(dequeue(&mut queue, second).is_none());
    }
}
