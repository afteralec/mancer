use derive_more::Display;
use std::net::SocketAddr;
use std::path::Path;

const REM_GRPC_URL: &str = "REM_GRPC_URL";
const DEFAULT_REM_GRPC_URL: &str = "http://rem:50052";
const GRPC_ADDR: &str = "GRPC_ADDR";
const DEFAULT_GRPC_ADDR: &str = "0.0.0.0:50051";
const SMITHY_URL: &str = "SMITHY_URL";
const KEYS: &str = "/run/secrets/keys";

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display)]
pub enum Error {
    #[display("Missing {key}: {source}")]
    Missing {
        key: &'static str,
        source: std::env::VarError,
    },
    #[display("invalid {key} {configured}: {source}")]
    Addr {
        key: &'static str,
        configured: String,
        source: std::net::AddrParseError,
    },
    #[display("missing Nyx key {path}: {source}")]
    Key {
        path: String,
        source: std::io::Error,
    },
    #[display("Nyx key {path} is empty")]
    KeyEmpty { path: String },
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Missing { source, .. } => Some(source),
            Self::Addr { source, .. } => Some(source),
            Self::Key { source, .. } => Some(source),
            Self::KeyEmpty { .. } => None,
        }
    }
}

/// Values the `nyx` binary reads from the environment before the proxy starts.
#[derive(Clone, Debug)]
pub struct Config {
    rem_grpc_url: String,
    grpc_addr: SocketAddr,
    smithy_url: String,
    smithy_token: String,
}

impl Config {
    /// # Errors
    ///
    /// Returns an error when `SMITHY_URL` is missing, `/run/secrets/keys/nyx` cannot be read, or `GRPC_ADDR` is not a socket address.
    /// A missing `REM_GRPC_URL` uses `http://rem:50052`. A missing `GRPC_ADDR` uses `0.0.0.0:50051`.
    pub(crate) fn new() -> Result<Self> {
        let rem_grpc_url = mancer_common::env::get(REM_GRPC_URL, DEFAULT_REM_GRPC_URL);
        let configured = mancer_common::env::get(GRPC_ADDR, DEFAULT_GRPC_ADDR);
        let grpc_addr = configured.parse().map_err(|source| Error::Addr {
            key: GRPC_ADDR,
            configured,
            source,
        })?;

        Ok(Self {
            rem_grpc_url,
            grpc_addr,
            smithy_url: required(SMITHY_URL)?,
            smithy_token: sanctum_token()?,
        })
    }

    #[must_use]
    pub(crate) fn rem_grpc_url(&self) -> &str {
        &self.rem_grpc_url
    }

    #[must_use]
    pub(crate) const fn grpc_addr(&self) -> SocketAddr {
        self.grpc_addr
    }

    #[must_use]
    pub(crate) fn smithy_url(&self) -> &str {
        &self.smithy_url
    }

    #[must_use]
    pub(crate) fn smithy_token(&self) -> &str {
        &self.smithy_token
    }
}

fn required(key: &'static str) -> Result<String> {
    std::env::var(key).map_err(|source| Error::Missing { key, source })
}

fn sanctum_token() -> Result<String> {
    let path = Path::new(KEYS).join("nyx");
    let token = std::fs::read_to_string(&path).map_err(|source| Error::Key {
        path: path.display().to_string(),
        source,
    })?;
    let token = token.trim();
    if token.is_empty() {
        return Err(Error::KeyEmpty {
            path: path.display().to_string(),
        });
    }
    Ok(token.to_string())
}
