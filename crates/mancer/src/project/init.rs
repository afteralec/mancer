mod server;

use derive_more::{Display, From};
use server::{server, Error as ServerError};
use std::{
    path::Path,
    process::{Command, Stdio},
};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Io(std::io::Error),
    #[display("docker network create mancer failed: {_0}")]
    Network(std::process::ExitStatus),
    #[from]
    Server(ServerError),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Network(_) => None,
            Self::Server(error) => Some(error),
        }
    }
}

/// Runs project initialization for the project at `root`.
///
/// The server directory is `root/mancer/server`.
///
/// # Errors
///
/// Returns an error when the network cannot be created or the server cannot be installed.
pub fn init(root: &Path, verbose: bool, step: &mut dyn FnMut(&str, &str)) -> Result<()> {
    step(
        "Preparing the Docker network",
        "Prepared the Docker network",
    );
    ensure_network(verbose)?;
    server(&root.join("mancer").join("server"), verbose, step)?;
    Ok(())
}

/// Ensures the shared `mancer` Docker network exists.
///
/// # Errors
///
/// Returns an error when Docker cannot be invoked or the network cannot be created.
fn ensure_network(verbose: bool) -> Result<()> {
    let inspect = Command::new("docker")
        .args(["network", "inspect", "mancer"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if inspect.success() {
        return Ok(());
    }
    let mut create = Command::new("docker");
    create.args(["network", "create", "mancer"]);
    if !verbose {
        create.stdout(Stdio::null()).stderr(Stdio::null());
    }
    let status = create.status()?;
    if status.success() {
        return Ok(());
    }
    Err(Error::Network(status))
}
