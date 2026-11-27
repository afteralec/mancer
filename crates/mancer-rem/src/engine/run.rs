use crate::{
    cache::Cache,
    engine::{
        arrive::arrive,
        depart::{depart, is_quit},
        snapshots,
        snapshots::Snapshot,
        state::Players,
        tick::tick,
        Event, EventEmitter, Result, Signal, SignalReceiver,
    },
};
use mancer_common::player::DisconnectReason;
use tokio::{
    select,
    time::{interval, Duration},
};

const MILLIS_PER_LOOP: u64 = 50;

pub async fn run(
    mut signal_receiver: SignalReceiver,
    event_emitter: EventEmitter,
    cache: Cache,
    snapshot: Snapshot,
) -> Result<()> {
    let mut players = Players::new();
    let mut snapshots = snapshots::start(cache, snapshot.generation)?;

    let mut interval = interval(Duration::from_millis(MILLIS_PER_LOOP));
    let mut actions = Vec::new();

    loop {
        select! {
            biased;
            _ = interval.tick() => {
                let broadcast = tick(&mut actions);
                if broadcast.is_empty() {
                    continue;
                }

                tracing::debug!("REM produced broadcast: {broadcast:?}");
                if let Err(e) = event_emitter.emit(Event::Broadcast(broadcast)).await {
                    tracing::error!("Failed to send game output: {e}");
                    break;
                }
            }
            Some(signal) = signal_receiver.recv() => {
                match signal {
                    Signal::Action(action) => {
                        if !players.contains(action.player_id()) {
                            tracing::error!("Received action from unauthenticated player: {action:?}");
                            continue;
                        }
                        if is_quit(action.input()) {
                            depart(
                                &mut players,
                                &mut actions,
                                action.player_id(),
                                DisconnectReason::Quit,
                                &event_emitter,
                            )
                            .await;
                            continue;
                        }
                        actions.push(action);
                    },
                    Signal::NewPlayer(player_id) => {
                        players.insert(player_id);
                        arrive(player_id, &event_emitter).await;
                    },
                    Signal::Sessions(player_ids) => {
                        players = Players::from_iter(player_ids);
                        actions.retain(|action| players.contains(action.player_id()));
                    },
                    Signal::Stop => {
                        tracing::debug!("REM received stop signal");
                        break;
                    },
                    Signal::Disconnected { player_id, reason } => {
                        depart(&mut players, &mut actions, player_id, reason, &event_emitter).await;
                    },
                }
            }
            () = snapshots.due() => {
                snapshots.publish(&players);
            }
        }
    }

    snapshots.shutdown(&players).await;

    if let Err(e) = event_emitter.emit(Event::Stopped).await {
        tracing::error!("Failed to send stopped event: {e}");
    }
    tracing::info!("REM stopped");
    Ok(())
}
