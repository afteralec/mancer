use crate::templates::{Error as TemplatesError, Templates};
use derive_more::{Display, From};
use std::path::Path;

mod engine;
mod proxy;
mod server;

use engine::engine;
use proxy::proxy;
use server::server;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Templates(TemplatesError),
    #[from]
    Io(std::io::Error),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Templates(e) => Some(e),
            Self::Io(e) => Some(e),
        }
    }
}

const PROJECT: &[(&str, &str)] = &[
    ("Cargo.toml", "project:Cargo.toml"),
    (".env.example", "project:.env.example"),
    (".env", "project:.env.example"),
    (".dockerignore", "project:.dockerignore"),
    ("data/assets/title.txt", "data:assets:title.txt"),
    ("data/assets/logo.txt", "data:assets:logo.txt"),
];

const DOCKER: &[(&str, &str)] = &[
    ("compose.yaml", "docker:compose.yaml"),
    ("compose.local.yaml", "docker:compose.local.yaml"),
];

/// Writes the project files, then the engine, proxy, and server.
///
/// `wrote` is called with `(done, total)` before the first file and after each file, including the server env symlink. `total` is the number of files those writes produce.
///
/// # Errors
///
/// Returns an error when a directory cannot be created, a template cannot be rendered, or a file cannot be written.
pub fn scaffold(
    path: &Path,
    templates: &Templates,
    context: &minijinja::Value,
    wrote: &mut dyn FnMut(u64, u64),
) -> Result<()> {
    let total = (PROJECT.len()
        + DOCKER.len()
        + engine::CRATE.len()
        + engine::DOCKER.len()
        + proxy::CRATE.len()
        + proxy::DOCKER.len()
        + server::APP.len()
        + server::DOCKER.len()
        + 1) as u64;
    let mut done = 0;
    wrote(done, total);
    let mut advance = || {
        done += 1;
        wrote(done, total);
    };
    let mancer_dir = path.join("mancer");
    let docker_dir = mancer_dir.join("docker");
    templates.write(path, PROJECT, context, &mut advance)?;
    templates.write(&docker_dir, DOCKER, context, &mut advance)?;
    engine(
        &mancer_dir.join("engine"),
        &docker_dir,
        templates,
        context,
        &mut advance,
    )?;
    proxy(
        &mancer_dir.join("proxy"),
        &docker_dir,
        templates,
        context,
        &mut advance,
    )?;
    server(
        &mancer_dir.join("server"),
        &docker_dir,
        templates,
        context,
        &mut advance,
    )?;
    Ok(())
}
