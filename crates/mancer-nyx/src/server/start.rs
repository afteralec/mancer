use crate::server::{builder::builder, Server};
use std::net::SocketAddr;

#[must_use]
pub fn start(grpc_addr: SocketAddr, rem_grpc_url: String) -> Server {
    tracing::info!("Server starting...");
    builder().start(grpc_addr, rem_grpc_url)
}
