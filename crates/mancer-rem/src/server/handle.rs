use crate::server::{
    spawn::spawn, BroadcastReceiver, Command, CommandReceiver, Event, EventEmitter,
};
use mancer_common::pb::{Action, Broadcast};
use tokio::{
    sync::{broadcast, mpsc},
    task::JoinHandle,
};
use tokio_stream::{Stream, StreamExt};
use tonic::{Status, Streaming};

pub struct Connection {
    pub(crate) inbound: Streaming<Action>,
    pub(crate) outbound: mpsc::Sender<Result<Broadcast, Status>>,
}

pub async fn handle(
    mut commands: CommandReceiver,
    mut connections: mpsc::Receiver<Connection>,
    event_emitter: EventEmitter,
    broadcast_receiver: BroadcastReceiver,
    shutdown_tx: mpsc::Sender<()>,
) {
    let mut connection: Option<JoinHandle<()>> = None;
    loop {
        tokio::select! {
            Some(command) = commands.recv() => {
                if matches!(command, Command::Stop) {
                    tracing::info!("REM received stop signal");
                    let _ = shutdown_tx.send(()).await;
                    break;
                }
            }
            Some(incoming) = connections.recv() => {
                if let Some(current) = connection.take() {
                    current.abort();
                }
                let inbound = incoming.inbound;
                let outbound = incoming.outbound;
                let event_emitter = event_emitter.clone();
                let feed = broadcast_receiver.resubscribe();
                connection = Some(spawn(async move {
                    run_connection(inbound, outbound, feed, event_emitter).await;
                    Ok::<(), String>(())
                }));
            }
        }
    }
}

pub async fn run_connection<S>(
    mut inbound: S,
    outbound: mpsc::Sender<Result<Broadcast, Status>>,
    mut broadcasts: broadcast::Receiver<Broadcast>,
    event_emitter: EventEmitter,
) where
    S: Stream<Item = Result<Action, Status>> + Unpin,
{
    loop {
        tokio::select! {
            biased;
            incoming = inbound.next() => {
                match incoming {
                    Some(Ok(action)) => {
                        if handle_client(action, &event_emitter).await.is_err() {
                            break;
                        }
                    }
                    Some(Err(err)) => {
                        tracing::debug!("connect read failed: {err}");
                        break;
                    }
                    None => break,
                }
            }
            broadcast = broadcasts.recv() => {
                match broadcast {
                    Ok(broadcast) => {
                        if !send_message(&outbound, broadcast).await {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(skipped)) => {
                        tracing::debug!("connect lagged {skipped} broadcasts");
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }
}

async fn handle_client(action: Action, event_emitter: &EventEmitter) -> Result<(), ()> {
    event_emitter
        .emit(Event::Action(action))
        .await
        .map_err(|_| ())?;
    Ok(())
}

async fn send_message(
    outbound: &mpsc::Sender<Result<Broadcast, Status>>,
    broadcast: Broadcast,
) -> bool {
    outbound.send(Ok(broadcast)).await.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_stream::wrappers::ReceiverStream;

    #[tokio::test]
    async fn a_broadcast_is_written() {
        let (inbound_tx, inbound_rx) = mpsc::channel(1);
        let (outbound_tx, mut outbound_rx) = mpsc::channel(4);
        let (event_emitter, _event_rx) = Event::pair();
        let (broadcast_tx, broadcast_rx) = broadcast::channel(4);

        let connection = tokio::spawn(run_connection(
            ReceiverStream::new(inbound_rx),
            outbound_tx,
            broadcast_rx,
            event_emitter,
        ));

        let published = broadcast_tx.send(mancer_common::pb::Broadcast { messages: vec![] });
        assert!(published.is_ok(), "broadcast was not published");
        let written = outbound_rx.recv().await;
        assert!(
            matches!(written, Some(Ok(Broadcast { .. }))),
            "broadcast was not written"
        );

        drop(inbound_tx);
        drop(broadcast_tx);
        let finished = connection.await;
        assert!(finished.is_ok(), "connection task failed");
    }
}
