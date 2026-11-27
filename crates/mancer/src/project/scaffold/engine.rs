use crate::project::scaffold::Result;
use crate::templates::Templates;
use std::path::Path;

pub(super) const CRATE: &[(&str, &str)] = &[
    ("Cargo.toml", "engine:Cargo.toml"),
    ("src/main.rs", "engine:src:main.rs"),
];

pub(super) const DOCKER: &[(&str, &str)] = &[
    ("engine/Dockerfile", "docker:engine:Dockerfile"),
    ("engine/Dockerfile.local", "docker:engine:Dockerfile.local"),
];

/// Writes the engine crate and its Dockerfiles.
///
/// # Errors
///
/// Returns an error when a directory cannot be created, a template cannot be rendered, or a file cannot be written.
pub(super) fn engine(
    engine_dir: &Path,
    docker_dir: &Path,
    templates: &Templates,
    context: &minijinja::Value,
    wrote: &mut dyn FnMut(),
) -> Result<()> {
    templates.write(engine_dir, CRATE, context, wrote)?;
    templates.write(docker_dir, DOCKER, context, wrote)?;
    Ok(())
}
