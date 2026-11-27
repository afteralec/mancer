use derive_more::{Display, From};
use std::{
    path::Path,
    process::{Command, ExitStatus, Stdio},
};

pub(super) type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Io(std::io::Error),
    #[display("composer install failed: {source}")]
    Composer { source: Exit },
    #[display("publish migrations failed: {source}")]
    PublishMigrations { source: Exit },
    #[display("sail up failed: {source}")]
    SailUp { source: Exit },
    #[display("migrate failed: {source}")]
    Migrate { source: Exit },
    #[display("seed failed: {source}")]
    Seed { source: Exit },
    #[display("sail down failed: {source}")]
    SailDown { source: Exit },
    #[display("id {arg} failed: {source}")]
    Id { arg: String, source: Exit },
    #[display("id {arg} was not utf-8: {source}")]
    IdUtf8 {
        arg: String,
        source: std::string::FromUtf8Error,
    },
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::IdUtf8 { source, .. } => Some(source),
            Self::Composer { source }
            | Self::PublishMigrations { source }
            | Self::SailUp { source }
            | Self::Migrate { source }
            | Self::Seed { source }
            | Self::SailDown { source }
            | Self::Id { source, .. } => Some(source),
        }
    }
}

/// A command that exited without success.
#[derive(Debug)]
pub struct Exit {
    status: ExitStatus,
    output: String,
}

impl std::fmt::Display for Exit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.status)?;
        if !self.output.is_empty() {
            write!(f, "\n{}", self.output)?;
        }
        Ok(())
    }
}

impl std::error::Error for Exit {}

fn command_output(command: &mut Command) -> Result<std::process::Output> {
    Ok(command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()?)
}

fn run(command: &mut Command, verbose: bool) -> Result<std::result::Result<(), Exit>> {
    if verbose {
        let status = command.status()?;
        if status.success() {
            return Ok(Ok(()));
        }
        return Ok(Err(Exit {
            status,
            output: String::new(),
        }));
    }
    Ok(ok_output(&command_output(command)?))
}

fn ok_output(output: &std::process::Output) -> std::result::Result<(), Exit> {
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let text = if stderr.trim().is_empty() {
        stdout
    } else {
        stderr
    };
    Err(Exit {
        status: output.status,
        output: text.trim().to_string(),
    })
}

/// Initializes the server.
///
/// # Errors
///
/// Returns an error when composer install, Sail, publishing migrations, migrate, or seed fails.
pub(super) fn server(dir: &Path, verbose: bool, step: &mut dyn FnMut(&str, &str)) -> Result<()> {
    composer_install(dir, verbose, step)?;
    let seeded = (|| {
        sail_up(dir, verbose, step)?;
        publish_migrations(dir, verbose, step)?;
        migrate(dir, verbose, step)?;
        seed(dir, verbose, step)
    })();
    let stopped = sail_down(dir, verbose, step);
    seeded?;
    stopped
}

/// Installs server dependencies through Docker Compose.
///
/// # Errors
///
/// Returns an error when `id` or Docker cannot be invoked, or composer install fails.
fn composer_install(
    server_dir: &Path,
    verbose: bool,
    step: &mut dyn FnMut(&str, &str),
) -> Result<()> {
    step(
        "Installing server dependencies",
        "Installed server dependencies",
    );
    let user = Command::new("id").arg("-u").output()?;
    if !user.status.success() {
        return Err(Error::Id {
            arg: "-u".to_string(),
            source: Exit {
                status: user.status,
                output: String::from_utf8_lossy(&user.stderr).trim().to_string(),
            },
        });
    }
    let user = String::from_utf8(user.stdout).map_err(|source| Error::IdUtf8 {
        arg: "-u".to_string(),
        source,
    })?;
    let group = Command::new("id").arg("-g").output()?;
    if !group.status.success() {
        return Err(Error::Id {
            arg: "-g".to_string(),
            source: Exit {
                status: group.status,
                output: String::from_utf8_lossy(&group.stderr).trim().to_string(),
            },
        });
    }
    let group = String::from_utf8(group.stdout).map_err(|source| Error::IdUtf8 {
        arg: "-g".to_string(),
        source,
    })?;
    let mut command = Command::new("docker");
    command
        .current_dir(server_dir)
        .env("WWWUSER", user.trim())
        .env("WWWGROUP", group.trim())
        .args([
            "compose",
            "-f",
            "compose.sail.yaml",
            "run",
            "--rm",
            "--build",
            "-T",
            "laravel.test",
            "bash",
            "-lc",
            "composer install --no-interaction --prefer-dist && composer run-script post-create-project-cmd",
        ]);
    run(&mut command, verbose)?.map_err(|source| Error::Composer { source })?;
    Ok(())
}

/// Publishes the Morpheus migrations through `vendor/bin/sail`.
///
/// # Errors
///
/// Returns an error when Sail cannot be invoked or publishing fails.
fn publish_migrations(dir: &Path, verbose: bool, step: &mut dyn FnMut(&str, &str)) -> Result<()> {
    step("Publishing migrations", "Published migrations");
    let mut command = Command::new("vendor/bin/sail");
    command.current_dir(dir).args([
        "artisan",
        "vendor:publish",
        "--tag=morpheus-migrations",
        "--no-interaction",
    ]);
    run(&mut command, verbose)?.map_err(|source| Error::PublishMigrations { source })?;
    Ok(())
}

/// Runs the database migrations through `vendor/bin/sail`.
///
/// # Errors
///
/// Returns an error when Sail cannot be invoked or migrate fails.
fn migrate(dir: &Path, verbose: bool, step: &mut dyn FnMut(&str, &str)) -> Result<()> {
    step("Migrating the database", "Migrated the database");
    let mut command = Command::new("vendor/bin/sail");
    command
        .current_dir(dir)
        .args(["artisan", "migrate", "--force", "--no-interaction"]);
    run(&mut command, verbose)?.map_err(|source| Error::Migrate { source })?;
    Ok(())
}

/// Seeds the database through `vendor/bin/sail`.
///
/// # Errors
///
/// Returns an error when Sail cannot be invoked or seed fails.
fn seed(dir: &Path, verbose: bool, step: &mut dyn FnMut(&str, &str)) -> Result<()> {
    step("Seeding the database", "Seeded the database");
    let mut command = Command::new("vendor/bin/sail");
    command
        .current_dir(dir)
        .args(["artisan", "db:seed", "--force", "--no-interaction"]);
    run(&mut command, verbose)?.map_err(|source| Error::Seed { source })?;
    Ok(())
}

/// Starts Sail in the background.
///
/// # Errors
///
/// Returns an error when Sail cannot be invoked or `sail up` fails.
fn sail_up(dir: &Path, verbose: bool, step: &mut dyn FnMut(&str, &str)) -> Result<()> {
    step("Starting Sail", "Started Sail");
    let mut command = Command::new("vendor/bin/sail");
    command.current_dir(dir).args(["up", "-d"]);
    run(&mut command, verbose)?.map_err(|source| Error::SailUp { source })?;
    Ok(())
}

/// Stops Sail.
///
/// # Errors
///
/// Returns an error when Sail cannot be invoked or `sail down` fails.
fn sail_down(dir: &Path, verbose: bool, step: &mut dyn FnMut(&str, &str)) -> Result<()> {
    step("Stopping Sail", "Stopped Sail");
    let mut command = Command::new("vendor/bin/sail");
    command.current_dir(dir).arg("down");
    run(&mut command, verbose)?.map_err(|source| Error::SailDown { source })?;
    Ok(())
}
