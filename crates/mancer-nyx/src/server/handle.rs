use crate::server::{Broadcast, Command, CommandReceiver, Error, Event, EventEmitter, Result};
use mancer_common::{
    pb::{client::Client as RemClient, Action, Broadcast as PbBroadcast},
    retry::Retry,
};
use std::collections::VecDeque;
use tokio::{sync::mpsc, task::JoinHandle};
use tokio_stream::wrappers::ReceiverStream;

struct Connection {
    writer: mpsc::Sender<Action>,
    incoming: mpsc::Receiver<PbBroadcast>,
    reader: JoinHandle<()>,
}

enum Pending {
    NewPlayer(mancer_common::player::Id),
    Disconnected {
        player_id: mancer_common::player::Id,
        reason: mancer_common::player::DisconnectReason,
    },
    Action(mancer_common::pb::Action),
}

pub async fn handle(
    event_emitter: EventEmitter,
    mut command_receiver: CommandReceiver,
    shutdown_tx: mpsc::Sender<()>,
    url: String,
) -> Result<()> {
    tracing::debug!("Starting server handler");
    let mut rem: Option<RemClient> = None;
    let mut connection: Option<Connection> = None;
    let mut pending = VecDeque::new();
    let mut retry = connect(&url, &mut rem, &mut connection).await?;

    loop {
        let connected = connection.is_some();
        let retrying = matches!(retry, Retry::Again(()));
        tokio::select! {
            Some(command) = command_receiver.recv() => {
                match command {
                    Command::Stop => {
                        tracing::info!("Server received stop command");
                        close(connection);
                        let _ = shutdown_tx.send(()).await;
                        break;
                    }
                    Command::Disconnected { player_id, reason } => {
                        deliver(
                            Pending::Disconnected { player_id, reason },
                            &mut rem,
                            &mut connection,
                            &mut pending,
                            &event_emitter,
                            &mut retry,
                        )
                        .await?;
                    }
                    Command::NewPlayer(player_id) => {
                        deliver(
                            Pending::NewPlayer(player_id),
                            &mut rem,
                            &mut connection,
                            &mut pending,
                            &event_emitter,
                            &mut retry,
                        )
                        .await?;
                    }
                    Command::Action(action) => {
                        deliver(
                            Pending::Action(action),
                            &mut rem,
                            &mut connection,
                            &mut pending,
                            &event_emitter,
                            &mut retry,
                        )
                        .await?;
                    }
                    Command::Holding => report_holding(&mut rem).await,
                    Command::Sessions(player_ids) => {
                        push_sessions(
                            player_ids,
                            &mut rem,
                            &mut connection,
                            &mut pending,
                            &event_emitter,
                            &mut retry,
                        )
                        .await?;
                    }
                }
            }
            message = async {
                let connection = connection.as_mut()?;
                connection.incoming.recv().await
            }, if connected => {
                match message {
                    Some(message) => {
                        if let Err(err) = resolve_broadcast(&event_emitter, message).await {
                            tracing::error!("Failed to resolve Rem broadcast: {err}");
                            hold(&event_emitter, &mut connection, &mut retry).await?;
                        }
                    }
                    None => hold(&event_emitter, &mut connection, &mut retry).await?,
                }
            }
            () = Retry::wait(), if retrying => {
                retry = connect(&url, &mut rem, &mut connection).await?;
            }
        }
    }

    drop(rem);
    tracing::debug!("Server handler stopped");
    Ok(())
}

async fn connect(
    url: &str,
    rem: &mut Option<RemClient>,
    connection: &mut Option<Connection>,
) -> Result<Retry<()>> {
    match dial(url).await {
        Ok((connected, dialed)) => {
            drop(rem.replace(connected));
            drop(connection.replace(dialed));
            tracing::info!("connected to Rem at {url}");
            Ok(Retry::Idle)
        }
        Err(err) => {
            tracing::error!("Failed to connect to Rem at {url}: {err}");
            Ok(Retry::Again(()))
        }
    }
}

async fn dial(url: &str) -> Result<(RemClient, Connection)> {
    let (outbound_tx, outbound_rx) = mpsc::channel(128);
    let mut rem = RemClient::connect(url)
        .await
        .map_err(|err| Error::from(err.to_string()))?;
    let inbound = rem
        .connect_players(ReceiverStream::new(outbound_rx))
        .await
        .map_err(|err| Error::from(err.to_string()))?;

    let (incoming_tx, incoming_rx) = mpsc::channel(128);
    let reader = tokio::spawn(async move {
        let mut inbound = inbound;
        while let Ok(Some(message)) = inbound.message().await {
            if incoming_tx.send(message).await.is_err() {
                break;
            }
        }
        tracing::debug!("Rem connection ended");
    });
    Ok((
        rem,
        Connection {
            writer: outbound_tx,
            incoming: incoming_rx,
            reader,
        },
    ))
}

async fn flush(
    rem: &mut RemClient,
    connection: &Connection,
    pending: &mut VecDeque<Pending>,
) -> Result<()> {
    while let Some(item) = pending.pop_front() {
        if let Err(err) = write(rem, connection, &item).await {
            pending.push_front(item);
            return Err(err);
        }
    }
    Ok(())
}

async fn write(rem: &mut RemClient, connection: &Connection, item: &Pending) -> Result<()> {
    match item {
        Pending::Action(action) => {
            connection
                .writer
                .send(action.clone())
                .await
                .map_err(|err| Error::from(err.to_string()))?;
        }
        Pending::NewPlayer(player_id) => {
            rem.new_player(*player_id)
                .await
                .map_err(|err| Error::from(err.to_string()))?;
        }
        Pending::Disconnected { player_id, reason } => {
            rem.disconnected(*player_id, *reason)
                .await
                .map_err(|err| Error::from(err.to_string()))?;
        }
    }
    Ok(())
}

fn close(connection: Option<Connection>) {
    if let Some(connection) = connection {
        connection.reader.abort();
        drop(connection.writer);
    }
}

async fn hold(
    event_emitter: &EventEmitter,
    connection: &mut Option<Connection>,
    retry: &mut Retry<()>,
) -> Result<()> {
    close(connection.take());
    event_emitter.emit(Event::HoldPlease).await?;
    *retry = Retry::Again(());
    Ok(())
}

async fn push_sessions(
    player_ids: Vec<mancer_common::player::Id>,
    rem: &mut Option<RemClient>,
    connection: &mut Option<Connection>,
    pending: &mut VecDeque<Pending>,
    event_emitter: &EventEmitter,
    retry: &mut Retry<()>,
) -> Result<()> {
    let Some(client) = rem.as_mut() else {
        tracing::debug!("sessions with no Rem client");
        return Ok(());
    };
    if connection.is_none() {
        tracing::debug!("sessions with no Rem stream");
        return Ok(());
    }
    if let Err(err) = client.sessions(&player_ids).await {
        tracing::error!("Rem sessions call failed: {err}");
        return hold(event_emitter, connection, retry).await;
    }
    let flushed = {
        let Some(current) = connection.as_ref() else {
            return Ok(());
        };
        flush(client, current, pending).await
    };
    if let Err(err) = flushed {
        tracing::error!("Failed to flush the Rem connection: {err}");
        return hold(event_emitter, connection, retry).await;
    }
    event_emitter.emit(Event::ReleaseHold).await?;
    Ok(())
}

async fn report_holding(rem: &mut Option<RemClient>) {
    let Some(rem) = rem.as_mut() else {
        tracing::debug!("holding with no Rem client");
        return;
    };
    if let Err(err) = rem.holding().await {
        tracing::error!("Rem holding call failed: {err}");
    }
}

async fn deliver(
    item: Pending,
    rem: &mut Option<RemClient>,
    connection: &mut Option<Connection>,
    pending: &mut VecDeque<Pending>,
    event_emitter: &EventEmitter,
    retry: &mut Retry<()>,
) -> Result<()> {
    let written = {
        let (Some(current), Some(rem)) = (connection.as_mut(), rem.as_mut()) else {
            pending.push_back(item);
            return Ok(());
        };
        write(rem, current, &item).await
    };
    if let Err(err) = written {
        tracing::error!("Rem connection write failed: {err}");
        pending.push_front(item);
        hold(event_emitter, connection, retry).await?;
    }
    Ok(())
}

async fn resolve_broadcast(event_emitter: &EventEmitter, broadcast: PbBroadcast) -> Result<()> {
    event_emitter
        .emit(Event::Broadcast(Broadcast::new(broadcast)))
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn failed_dial_leaves_the_connection_closed() {
        let dialed = dial("not-a-url").await;
        assert!(dialed.is_err(), "dial to an invalid url succeeded");
    }

    #[tokio::test]
    async fn a_login_is_remembered_while_the_connection_is_down() {
        let mut rem = None;
        let mut connection = None;
        let mut pending = VecDeque::new();
        let (event_emitter, _event_receiver) = Event::pair();
        let mut retry = Retry::Again(());
        let player_id = mancer_common::player::Id::from(uuid::Uuid::now_v7());
        let remembered = deliver(
            Pending::NewPlayer(player_id),
            &mut rem,
            &mut connection,
            &mut pending,
            &event_emitter,
            &mut retry,
        )
        .await;
        drop(rem);
        assert!(remembered.is_ok(), "login was not remembered");
        assert!(connection.is_none(), "a closed connection was stored");
        assert_eq!(pending.len(), 1, "login was not queued");
    }
}
