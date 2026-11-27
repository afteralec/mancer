use crate::proxy::session::Id;
use derive_more::{Display, From};
use mancer_common::player;
use tokio::sync::mpsc;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Send(mpsc::error::SendError<Event>),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Send(e) => Some(e),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndedReason {
    Quit,
    Disconnected,
    Stopped,
    WriteError,
    WriteAndQuit,
}

#[derive(Debug)]
pub enum Event {
    Authenticated {
        id: Id,
        player_id: player::Id,
    },
    Action {
        id: Id,
        action: player::Action,
    },
    Disconnected {
        id: Id,
        player_id: player::Id,
        reason: player::DisconnectReason,
    },
    Ended {
        id: Id,
        reason: EndedReason,
    },
}

impl Event {
    pub(crate) fn receiver() -> EventReceiver {
        let (tx, rx) = mpsc::channel(100);
        let emitter = EventEmitter::new(tx);
        EventReceiver::new(emitter, rx)
    }
}

#[derive(Debug, Clone)]
pub struct EventEmitter {
    tx: mpsc::Sender<Event>,
}

impl EventEmitter {
    pub(crate) const fn new(tx: mpsc::Sender<Event>) -> Self {
        Self { tx }
    }

    pub(crate) async fn emit(&self, event: Event) -> Result<()> {
        self.tx.send(event).await.map_err(Error::from)
    }
}

#[derive(Debug)]
pub struct EventReceiver {
    emitter: EventEmitter,
    rx: mpsc::Receiver<Event>,
}

impl EventReceiver {
    pub(crate) const fn new(emitter: EventEmitter, rx: mpsc::Receiver<Event>) -> Self {
        Self { emitter, rx }
    }

    pub(crate) fn emitter(&self) -> EventEmitter {
        self.emitter.clone()
    }

    pub(crate) async fn recv(&mut self) -> Option<Event> {
        self.rx.recv().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{timeout, Duration};

    fn test_id() -> Id {
        Id::new()
    }

    fn test_player_id() -> player::Id {
        player::Id::from(uuid::Uuid::now_v7())
    }

    #[tokio::test]
    async fn test_event_receiver_creation() {
        let receiver = Event::receiver();

        assert_eq!(receiver.emitter().tx.capacity(), 100);
    }

    #[tokio::test]
    async fn test_emitter_new() {
        let (tx, _rx) = mpsc::channel(50);
        let emitter = EventEmitter::new(tx);

        assert_eq!(emitter.tx.capacity(), 50);
    }

    #[tokio::test]
    async fn test_emit_and_receive_authenticated_event() -> Result<()> {
        let mut receiver = Event::receiver();
        let emitter = receiver.emitter();
        let id = test_id();
        let player_id = test_player_id();

        emitter.emit(Event::Authenticated { id, player_id }).await?;

        let event = receiver.recv().await;
        assert!(event.is_some());
        assert!(
            matches!(event, Some(Event::Authenticated { id: received_id, player_id: received_player_id })
                if received_id == id && received_player_id == player_id)
        );

        Ok(())
    }

    #[tokio::test]
    async fn test_emit_and_receive_ended_event() -> Result<()> {
        let mut receiver = Event::receiver();
        let emitter = receiver.emitter();
        let id = test_id();

        emitter
            .emit(Event::Ended {
                id,
                reason: EndedReason::Quit,
            })
            .await?;

        let event = receiver.recv().await;
        assert!(event.is_some());
        assert!(
            matches!(event, Some(Event::Ended { id: received_id, reason: EndedReason::Quit }) if received_id == id)
        );

        Ok(())
    }

    #[tokio::test]
    async fn test_receiver_new() {
        let (tx, rx) = mpsc::channel(10);
        let emitter = EventEmitter::new(tx);
        let receiver = EventReceiver::new(emitter.clone(), rx);

        assert!(receiver.emitter().tx.same_channel(&emitter.tx));
    }

    #[tokio::test]
    async fn test_receiver_emitter_clone() -> Result<()> {
        let mut receiver = Event::receiver();
        let emitter1 = receiver.emitter();
        let emitter2 = receiver.emitter();
        let id1 = test_id();
        let id2 = test_id();

        emitter1
            .emit(Event::Authenticated {
                id: id1,
                player_id: test_player_id(),
            })
            .await?;
        emitter2
            .emit(Event::Ended {
                id: id2,
                reason: EndedReason::Disconnected,
            })
            .await?;

        let event1 = receiver.recv().await;
        let event2 = receiver.recv().await;

        assert!(event1.is_some());
        assert!(event2.is_some());
        assert!(matches!(event1, Some(Event::Authenticated { .. })));
        assert!(matches!(event2, Some(Event::Ended { .. })));

        Ok(())
    }

    #[tokio::test]
    async fn test_emit_error_when_receiver_dropped() {
        let receiver = Event::receiver();
        let emitter = receiver.emitter();
        let id = test_id();

        drop(receiver);

        let result = emitter
            .emit(Event::Ended {
                id,
                reason: EndedReason::Disconnected,
            })
            .await;

        assert!(result.is_err());
        assert!(matches!(result, Err(Error::Send(_))));
    }

    #[tokio::test]
    async fn test_multiple_events_in_order() -> Result<()> {
        let mut receiver = Event::receiver();
        let emitter = receiver.emitter();
        let id1 = test_id();
        let id2 = test_id();
        let id3 = test_id();
        let player_id = test_player_id();

        emitter
            .emit(Event::Action {
                id: id1,
                action: player::Action::new(player_id, "look"),
            })
            .await?;
        emitter
            .emit(Event::Authenticated { id: id2, player_id })
            .await?;
        emitter
            .emit(Event::Ended {
                id: id3,
                reason: EndedReason::Stopped,
            })
            .await?;

        let event1 = receiver.recv().await;
        let event2 = receiver.recv().await;
        let event3 = receiver.recv().await;

        assert!(matches!(event1, Some(Event::Action { .. })));
        assert!(matches!(event2, Some(Event::Authenticated { .. })));
        assert!(matches!(event3, Some(Event::Ended { .. })));

        Ok(())
    }

    #[tokio::test]
    async fn test_recv_timeout_when_no_events() {
        let mut receiver = Event::receiver();

        let result = timeout(Duration::from_millis(10), receiver.recv()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_different_session_ids() -> Result<()> {
        let mut receiver = Event::receiver();
        let emitter = receiver.emitter();
        let id1 = test_id();
        let id2 = test_id();

        // Ensure we have different IDs
        assert_ne!(id1, id2);

        emitter
            .emit(Event::Ended {
                id: id1,
                reason: EndedReason::Quit,
            })
            .await?;
        emitter
            .emit(Event::Ended {
                id: id2,
                reason: EndedReason::Disconnected,
            })
            .await?;

        let event1 = receiver.recv().await;
        let event2 = receiver.recv().await;

        assert!(
            matches!(event1, Some(Event::Ended { id, reason: EndedReason::Quit }) if id == id1)
        );
        assert!(
            matches!(event2, Some(Event::Ended { id, reason: EndedReason::Disconnected }) if id == id2)
        );

        Ok(())
    }
}
