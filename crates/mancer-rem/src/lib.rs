use tokio::signal::unix::{signal, SignalKind};
use tracing_subscriber::{fmt::format::FmtSpan, EnvFilter};

mod bridge;
mod cache;
mod command;
mod engine;
mod error;
mod server;
mod spawn;

use bridge::{bridge, Bridge};
use command::{
    Command, Error as CommandError, Receiver as CommandReceiver, Sender as CommandSender,
};
use spawn::spawn;

pub use error::{Error, Result};

/// Starts Rem and stops it on `SIGINT` or `SIGTERM`.
///
/// # Errors
///
/// Returns an error when startup fails, a shutdown signal cannot be installed, or the bridge fails to stop.
pub async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_span_events(FmtSpan::FULL)
        .init();

    let cache = cache::start().await?;
    let engine = engine::start(cache).await?;
    let server = server::start();

    let (command_sender, command_receiver) = command::pair();
    let handle = spawn(bridge(command_receiver, engine, server));
    let bridge = Bridge::new(handle, command_sender);

    let mut sigint = signal(SignalKind::interrupt()).map_err(Error::from)?;
    let mut sigterm = signal(SignalKind::terminate()).map_err(Error::from)?;

    tokio::select! {
        _ = sigint.recv() => {
            tracing::debug!("SIGINT received, stopping services...");
            bridge.stop().await?;
        }
        _ = sigterm.recv() => {
            tracing::debug!("SIGTERM received, stopping services...");
            bridge.stop().await?;
        }
    }

    tracing::info!("REM stopped");
    Ok(())
}
