use super::{Command, CommandReceiver, Event, EventEmitter, Protocol, Result};
use crate::proxy::Stream;
use mancer_common::assets::Assets;
use nectar::TelnetCodec;
use std::net::SocketAddr;
use tokio::{net::TcpListener, select};
use tokio_util::codec::Framed;
use tokio_websockets::ServerBuilder;

const KILOBYTE: usize = 1024;
const SIXTEEN_KILOBYTES: usize = 16 * KILOBYTE;

// TODO: Let this accept a struct that adheres to Accept that gets called as a callback when the listener accepts a connection
// TODO: this way we avoid sending the stream in an event; it's huge
pub async fn listen(
    protocol: Protocol,
    addr: SocketAddr,
    _assets: Assets,
    mut command_receiver: CommandReceiver,
    event_emitter: EventEmitter,
) -> Result<()> {
    let tcp_listener = TcpListener::bind(addr).await?;
    let ws_server_builder = ServerBuilder::new();

    tracing::info!("Now accepting {protocol:?} connections at {addr}");

    loop {
        select! {
            accept = tcp_listener.accept() => {
                let (tcp_stream, accepted_addr) = accept?;

                tracing::info!("Accepted {protocol:?} connection from {accepted_addr}");

                let stream = match protocol {
                    Protocol::Telnet => {
                        let framed = Framed::new(tcp_stream, TelnetCodec::new(SIXTEEN_KILOBYTES));
                        Stream::Telnet(framed)
                    }
                    Protocol::WebSocket => {
                        let (_, ws_stream) = ws_server_builder.accept(tcp_stream).await?;
                        Stream::WebSocket(ws_stream)
                    }
                };

                event_emitter
                    .emit(Event::Accepted {
                        protocol,
                        addr: accepted_addr,
                        stream: Box::new(stream),
                    })
                    .await?;
            }
            command = command_receiver.recv() => {
                if let Some(command) = command {
                    match command {
                        Command::Stop => {
                            tracing::debug!("{protocol:?} listener received stop command");
                            tracing::info!("{protocol:?} listener at {addr} stopping");
                            break;
                        }
                    }
                }
            }
        }
    }

    event_emitter
        .emit(Event::Shutdown { protocol, addr })
        .await?;
    tracing::info!("{protocol:?} listener at {addr} stopped");

    Ok(())
}
