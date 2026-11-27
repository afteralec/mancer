use super::Protocol;
use crate::proxy::Stream;
use derive_more::{Display, From};
use std::net::SocketAddr;
use tokio::sync::mpsc;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Send(mpsc::error::SendError<Event>),
    #[from]
    Io(std::io::Error),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Send(e) => Some(e),
            Self::Io(e) => Some(e),
        }
    }
}

#[derive(Debug)]
pub enum Event {
    Accepted {
        protocol: Protocol,
        addr: SocketAddr,
        stream: Box<Stream>,
    },
    Shutdown {
        protocol: Protocol,
        addr: SocketAddr,
    },
}

impl Event {
    pub(crate) fn receiver() -> Receiver {
        let (tx, rx) = mpsc::channel(100);
        Receiver::new(Emitter::new(tx), rx)
    }
}

#[derive(Debug, Clone)]
pub struct Emitter {
    tx: mpsc::Sender<Event>,
}

impl Emitter {
    pub(crate) const fn new(tx: mpsc::Sender<Event>) -> Self {
        Self { tx }
    }

    pub(crate) async fn emit(&self, event: Event) -> Result<()> {
        self.tx.send(event).await.map_err(Error::from)
    }
}

#[derive(Debug)]
pub struct Receiver {
    emitter: Emitter,
    rx: mpsc::Receiver<Event>,
}

impl Receiver {
    pub(crate) const fn new(emitter: Emitter, rx: mpsc::Receiver<Event>) -> Self {
        Self { emitter, rx }
    }

    pub(crate) async fn recv(&mut self) -> Option<Event> {
        self.rx.recv().await
    }

    pub(crate) fn emitter(&self) -> Emitter {
        self.emitter.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};
    use tokio::time::{timeout, Duration};

    fn test_addr() -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080)
    }

    #[tokio::test]
    async fn test_event_receiver_creation() {
        let receiver = Event::receiver();

        assert_eq!(receiver.emitter().tx.capacity(), 100);
    }

    #[tokio::test]
    async fn test_emitter_new() {
        let (tx, _rx) = mpsc::channel(50);
        let emitter = Emitter::new(tx);

        assert_eq!(emitter.tx.capacity(), 50);
    }

    #[tokio::test]
    async fn test_emit_and_receive_shutdown_event() -> Result<()> {
        let mut receiver = Event::receiver();
        let emitter = receiver.emitter();
        let addr = test_addr();

        emitter
            .emit(Event::Shutdown {
                protocol: Protocol::WebSocket,
                addr,
            })
            .await?;

        let event = receiver.recv().await;
        assert!(event.is_some());
        assert!(
            matches!(event, Some(Event::Shutdown { protocol: Protocol::WebSocket, addr: a }) if a == addr)
        );

        Ok(())
    }

    #[tokio::test]
    async fn test_receiver_new() {
        let (tx, rx) = mpsc::channel(10);
        let emitter = Emitter::new(tx);
        let receiver = Receiver::new(emitter.clone(), rx);

        assert!(receiver.emitter().tx.same_channel(&emitter.tx));
    }

    #[tokio::test]
    async fn test_emit_error_when_receiver_dropped() {
        let receiver = Event::receiver();
        let emitter = receiver.emitter();
        let addr = test_addr();

        drop(receiver);

        let result = emitter
            .emit(Event::Shutdown {
                protocol: Protocol::Telnet,
                addr,
            })
            .await;

        assert!(result.is_err());
        assert!(matches!(result, Err(Error::Send(_))));
    }

    #[tokio::test]
    async fn test_recv_timeout_when_no_events() {
        let mut receiver = Event::receiver();

        let result = timeout(Duration::from_millis(10), receiver.recv()).await;
        assert!(result.is_err());
    }
}
