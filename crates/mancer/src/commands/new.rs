use crate::commands::Result;
use clap::Args;
use mancer::{project, templates};
use std::path::Path;

#[derive(Args)]
pub struct Input {
    /// Project name
    #[arg(value_name = "name")]
    name: Option<String>,

    /// Directory to write the project into
    #[arg(long, value_name = "path")]
    path: Option<String>,

    /// Show verbose output from underlying tools
    #[arg(short, long)]
    verbose: bool,

    /// Run without interactive prompts
    #[arg(short = 'n', long)]
    no_interaction: bool,
}

pub fn new(input: Input) -> Result<()> {
    let Input {
        name,
        path,
        verbose,
        no_interaction,
    } = input;
    let prompted = name.is_none();
    let name = match name {
        Some(name) => name,
        None if no_interaction => return Err("the project name is required".into()),
        None => prompt()?,
    };
    project_name(&name)?;

    let directory = path.unwrap_or_else(|| name.clone());
    let path = Path::new(&directory);
    if path.exists() {
        if !path.is_dir() {
            return Err(format!("{} is not a directory", path.display()).into());
        }
        if path.read_dir()?.next().is_some() {
            return Err(format!("{} is not empty", path.display()).into());
        }
    }

    let templates = project::templates()?;
    let context = mancer_root()?.map_or_else(
        || {
            templates::context! {
                name => name.as_str(),
            }
        },
        |mancer_root| {
            templates::context! {
                name => name.as_str(),
                mancer_root => mancer_root,
            }
        },
    );

    if verbose {
        project::scaffold(path, &templates, &context, &mut |_, _| {})?;
        project::init(path, verbose, &mut |_, _| {})?;
        return Ok(());
    }

    if !prompted {
        cliclack::intro("mancer new")?;
    }
    let files = cliclack::progress_bar(0).with_template(PROGRESS);
    files.start("Writing project files");
    if let Err(error) = project::scaffold(path, &templates, &context, &mut |done, total| {
        files.set_length(total);
        files.set_position(done);
    }) {
        files.error("Writing project files");
        return Err(error.into());
    }
    files.stop("Wrote project files");

    let mut open: Option<(cliclack::ProgressBar, String, String)> = None;
    let initialized = project::init(path, verbose, &mut |doing, done| {
        if let Some((spinner, _, finished)) = open.take() {
            spinner.stop(finished);
        }
        let spinner = cliclack::spinner().with_template(SPINNER);
        spinner.start(doing);
        open = Some((spinner, doing.to_string(), done.to_string()));
    });
    if let Some((spinner, doing, done)) = open {
        if initialized.is_err() {
            spinner.error(doing);
        } else {
            spinner.stop(done);
        }
    }

    initialized?;
    cliclack::outro(format!("Created {}", path.display()))?;

    Ok(())
}

/// The second row is blank. A trailing newline alone is dropped, so the row is a space.
const PROGRESS: &str = "{msg} [{elapsed_precise}] {bar:30.magenta} ({pos}/{len})\n ";
const SPINNER: &str = "{msg}\n ";

fn prompt() -> Result<String> {
    cliclack::intro("mancer new")?;
    Ok(cliclack::input("What is the name of your project?")
        .placeholder("rem")
        .validate(|value: &String| match project_name(value) {
            Ok(_) => Ok(()),
            Err(error) => Err(error.to_string()),
        })
        .interact()?)
}

fn project_name(name: &str) -> Result<&str> {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err("project name must contain a letter or number".into());
    };
    let valid = first.is_ascii_alphanumeric()
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err("project name must start with a letter or number and contain only letters, numbers, '-' and '_'".into());
    }
    Ok(name)
}

fn mancer_root() -> Result<Option<String>> {
    let Ok(value) = std::env::var("MANCER_ROOT") else {
        return Ok(None);
    };
    if value.is_empty() {
        return Ok(Some(String::new()));
    }
    let root =
        std::fs::canonicalize(&value).map_err(|err| format!("MANCER_ROOT was not found: {err}"))?;
    Ok(Some(root.to_string_lossy().into_owned()))
}

#[cfg(test)]
mod tests {
    use super::Result;

    fn render(id: &str, mancer_root: Option<&str>) -> Result<String> {
        let templates = mancer::project::templates()?;
        let context = mancer_root.map_or_else(
            || {
                mancer::templates::context! {
                    name => "rem",
                }
            },
            |mancer_root| {
                mancer::templates::context! {
                    name => "rem",
                    mancer_root => mancer_root,
                }
            },
        );
        Ok(templates.render(id, context)?)
    }

    #[test]
    fn workspace_without_root_has_no_patch() -> Result<()> {
        for mancer_root in [None, Some("")] {
            let rendered = render("project:Cargo.toml", mancer_root)?;
            if rendered.contains("[patch.crates-io]") {
                return Err(rendered.into());
            }
        }
        Ok(())
    }

    #[test]
    fn workspace_with_root_patches_the_crates() -> Result<()> {
        let rendered = render("project:Cargo.toml", Some("/src"))?;
        let patch = "\
[patch.crates-io]
mancer-common = { path = \"/src/crates/mancer-common\" }
mancer-rem = { path = \"/src/crates/mancer-rem\" }
mancer-nyx = { path = \"/src/crates/mancer-nyx\" }
";
        if !rendered.contains(patch) {
            return Err(rendered.into());
        }
        Ok(())
    }

    #[test]
    fn local_compose_without_root_watches_the_game_only() -> Result<()> {
        for mancer_root in [None, Some("")] {
            let rendered = render("docker:compose.local.yaml", mancer_root)?;
            if rendered.contains("entrypoint:") || rendered.contains("/src:") {
                return Err(rendered.into());
            }
        }
        Ok(())
    }

    #[test]
    fn local_compose_with_root_watches_the_framework_crates() -> Result<()> {
        let rendered = render("docker:compose.local.yaml", Some("/src"))?;
        for line in [
            "- \"/src/crates/mancer-nyx\"",
            "- \"/src/crates/mancer-rem\"",
            "- \"/src/crates/mancer-common\"",
            "- \"/src:/src\"",
            "cargo build && exec ../../target/debug/nyx",
            "cargo build && exec ../../target/debug/rem",
        ] {
            if !rendered.contains(line) {
                return Err(format!("{line} missing from {rendered}").into());
            }
        }
        Ok(())
    }

    #[test]
    fn composer_without_root_has_no_path_repository() -> Result<()> {
        for mancer_root in [None, Some("")] {
            let rendered = render("server:composer.json", mancer_root)?;
            if rendered.contains("repositories") || rendered.contains("packages/morpheus") {
                return Err(rendered.into());
            }
            if !rendered.contains("\"mancer/morpheus\": \"^0.1.0\"") || rendered.contains("boost:update") {
                return Err(rendered.into());
            }
            for line in [
                "\"setup\"",
                "\"post-update-cmd\"",
                "\"post-root-package-install\"",
                "\"post-create-project-cmd\"",
                "\"pre-package-uninstall\"",
                "@php artisan key:generate --ansi",
                "@php artisan vendor:publish --tag=laravel-assets --ansi --force",
                "Illuminate\\\\Foundation\\\\ComposerScripts::prePackageUninstall",
            ] {
                if !rendered.contains(line) {
                    return Err(format!("{line} missing from {rendered}").into());
                }
            }
        }
        Ok(())
    }

    #[test]
    fn composer_with_root_uses_the_package_path() -> Result<()> {
        let rendered = render("server:composer.json", Some("/src"))?;
        if !rendered.contains("\"url\": \"/src/packages/morpheus\"") {
            return Err(rendered.into());
        }
        if !rendered.contains("\"mancer/morpheus\": \"^0.1.0\"") || rendered.contains("boost:update") {
            return Err(rendered.into());
        }
        for line in [
            "\"setup\"",
            "\"post-update-cmd\"",
            "\"post-root-package-install\"",
            "\"post-create-project-cmd\"",
            "\"pre-package-uninstall\"",
            "@php artisan key:generate --ansi",
            "@php artisan vendor:publish --tag=laravel-assets --ansi --force",
            "Illuminate\\\\Foundation\\\\ComposerScripts::prePackageUninstall",
        ] {
            if !rendered.contains(line) {
                return Err(format!("{line} missing from {rendered}").into());
            }
        }
        Ok(())
    }

    #[test]
    fn sail_mounts_the_framework_only_with_root() -> Result<()> {
        for mancer_root in [None, Some("")] {
            let plain = render("server:compose.sail.yaml", mancer_root)?;
            if plain.contains("/src:") {
                return Err(plain.into());
            }
        }
        let rooted = render("server:compose.sail.yaml", Some("/src"))?;
        if !rooted.contains("- \"/src:/src\"") {
            return Err(rooted.into());
        }
        Ok(())
    }
}
