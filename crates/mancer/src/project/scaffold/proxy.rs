use crate::project::scaffold::Result;
use crate::templates::Templates;
use std::path::Path;

pub(super) const CRATE: &[(&str, &str)] = &[
    ("Cargo.toml", "proxy:Cargo.toml"),
    ("src/main.rs", "proxy:src:main.rs"),
];

pub(super) const DOCKER: &[(&str, &str)] = &[
    ("proxy/Dockerfile", "docker:proxy:Dockerfile"),
    ("proxy/Dockerfile.local", "docker:proxy:Dockerfile.local"),
];

/// Writes the proxy crate and its Dockerfiles.
///
/// # Errors
///
/// Returns an error when a directory cannot be created, a template cannot be rendered, or a file cannot be written.
pub(super) fn proxy(
    proxy_dir: &Path,
    docker_dir: &Path,
    templates: &Templates,
    context: &minijinja::Value,
    wrote: &mut dyn FnMut(),
) -> Result<()> {
    templates.write(proxy_dir, CRATE, context, wrote)?;
    templates.write(docker_dir, DOCKER, context, wrote)?;
    Ok(())
}
