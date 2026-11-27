mod bridge;
mod command;
mod config;
mod error;
mod proxy;
mod server;
mod spawn;

use bridge::{bridge, Bridge};
use command::{Command, CommandReceiver, CommandSender, Error as CommandError};
use spawn::spawn;

use config::Config;
use mancer_common::Assets;

pub use error::{Error, Result};
use tokio::signal::unix::{signal, SignalKind};
use tracing_subscriber::{fmt::format::FmtSpan, EnvFilter};

/// Starts the proxy and stops it on `SIGINT` or `SIGTERM`.
///
/// # Errors
///
/// Returns an error when configuration cannot be loaded, a shutdown signal cannot be installed, or the bridge fails to stop.
pub async fn main(assets: Assets) -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_span_events(FmtSpan::FULL)
        .init();

    let config = Config::new()?;
    let proxy = proxy::start(
        config.smithy_url().to_string(),
        config.smithy_token().to_string(),
        assets,
    )?;
    let server = server::start(config.grpc_addr(), config.rem_grpc_url().to_string());

    let (command_sender, command_receiver) = command::pair();
    let handle = spawn(bridge(command_receiver, proxy, server));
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

    tracing::info!("Nyx stopped");
    Ok(())
}
