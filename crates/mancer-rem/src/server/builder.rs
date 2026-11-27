use crate::server::{
    handle, service::Service, spawn, Broadcast, Command, Event, EventEmitter, Result, Server,
};
use mancer_common::pb::rem_server::RemServer;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use tokio::sync::mpsc;
use tonic::transport::Server as TonicServer;

#[derive(Debug)]
pub struct Builder {
    ip: IpAddr,
    port: u16,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            ip: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            port: 50051,
        }
    }
}

impl Builder {
    pub(crate) fn new() -> Self {
        Self {
            port: 50052,
            ..Default::default()
        }
    }

    pub(crate) fn start(self) -> Server {
        let addr = SocketAddr::new(self.ip, self.port);

        let (broadcast_emitter, broadcast_receiver) = Broadcast::pair();
        let (shutdown_tx, shutdown_rx) = mpsc::channel(1);
        let (command_sender, command_receiver) = Command::pair();
        let (event_emitter, event_receiver) = Event::pair();
        let (connection_tx, connection_rx) = mpsc::channel(1);

        let server_handle = spawn(serve(
            addr,
            shutdown_rx,
            connection_tx,
            event_emitter.clone(),
        ));
        let handler_handle = spawn(async move {
            handle::handle(
                command_receiver,
                connection_rx,
                event_emitter,
                broadcast_receiver,
                shutdown_tx,
            )
            .await;
            Ok::<(), String>(())
        });

        Server::new(
            server_handle,
            handler_handle,
            command_sender,
            event_receiver,
            broadcast_emitter,
        )
    }
}

async fn serve(
    addr: SocketAddr,
    mut shutdown_rx: mpsc::Receiver<()>,
    connections: mpsc::Sender<crate::server::handle::Connection>,
    event_emitter: EventEmitter,
) -> Result<()> {
    let service = Service::new(connections, event_emitter);
    tracing::info!("REM gRPC server serving on {addr}");
    TonicServer::builder()
        .add_service(RemServer::new(service))
        .serve_with_shutdown(addr, async move {
            let _ = shutdown_rx.recv().await;
            tracing::info!("REM gRPC server stopping");
        })
        .await?;
    tracing::info!("REM gRPC server stopped");
    Ok(())
}

#[must_use]
pub fn builder() -> Builder {
    Builder::new()
}
