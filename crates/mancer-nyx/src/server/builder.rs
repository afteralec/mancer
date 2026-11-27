use crate::server::{
    handle, service::Service, spawn, Command, CommandReceiver, CommandSender, Event, EventEmitter,
    EventReceiver, Server,
};
use mancer_common::pb::nyx_server::NyxServer;
use std::net::SocketAddr;
use tokio::sync::mpsc;
use tonic::transport::Server as TonicServer;

pub struct Builder {
    command_sender: CommandSender,
    command_receiver: CommandReceiver,
    event_emitter: EventEmitter,
    event_receiver: EventReceiver,
}

impl Builder {
    pub(crate) fn new() -> Self {
        let (command_sender, command_receiver) = Command::pair();
        let (event_emitter, event_receiver) = Event::pair();
        Self {
            command_sender,
            command_receiver,
            event_emitter,
            event_receiver,
        }
    }

    pub(crate) fn start(self, grpc_addr: SocketAddr, rem_grpc_url: String) -> Server {
        let (shutdown_tx, shutdown_rx) = mpsc::channel(1);
        let grpc_handle = spawn(serve(grpc_addr, shutdown_rx, self.event_emitter.clone()));
        let handler_handle = spawn(handle(
            self.event_emitter,
            self.command_receiver,
            shutdown_tx,
            rem_grpc_url,
        ));
        Server::new(
            grpc_handle,
            handler_handle,
            self.command_sender,
            self.event_receiver,
        )
    }
}

async fn serve(
    addr: SocketAddr,
    mut shutdown_rx: mpsc::Receiver<()>,
    event_emitter: EventEmitter,
) -> crate::server::Result<()> {
    let service = Service::new(event_emitter);
    tracing::info!("Nyx gRPC server serving on {addr}");
    TonicServer::builder()
        .add_service(NyxServer::new(service))
        .serve_with_shutdown(addr, async move {
            let _ = shutdown_rx.recv().await;
            tracing::info!("Nyx gRPC server stopping");
        })
        .await?;
    tracing::info!("Nyx gRPC server stopped");
    Ok(())
}

pub fn builder() -> Builder {
    Builder::new()
}
