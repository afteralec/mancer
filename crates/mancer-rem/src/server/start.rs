use crate::server::{builder, Server};

#[must_use]
pub fn start() -> Server {
    tracing::info!("Server starting...");
    builder().start()
}
