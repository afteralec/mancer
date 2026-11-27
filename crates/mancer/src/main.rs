mod commands;

use clap::builder::styling::{AnsiColor, Styles};
use clap::{Parser, Subcommand};
use commands::new::Input;
use commands::Result;

const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Magenta.on_default())
    .usage(AnsiColor::Magenta.on_default())
    .literal(AnsiColor::Yellow.on_default())
    .placeholder(AnsiColor::Yellow.on_default())
    .context(AnsiColor::Cyan.on_default());

const MANCER: &str = "\
╔╦╗┌─┐┌┐┌┌─┐┌─┐┬─┐
║║║├─┤││││  ├┤ ├┬┘
╩ ╩┴ ┴┘└┘└─┘└─┘┴└─";

#[derive(Parser)]
#[command(name = "mancer", styles = STYLES, override_usage = override_usage())]
#[command(before_help = before_help())]
#[command(about = about())]
#[command(version)]
#[command(arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new Mancer project
    #[command(override_usage = new_usage())]
    New(Input),
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::New(input) => commands::new::new(input)?,
    }
    Ok(())
}

fn override_usage() -> clap::builder::StyledStr {
    usage_line("mancer", &["command", "options"])
}

fn new_usage() -> clap::builder::StyledStr {
    usage_line("mancer new", &["name", "options"])
}

fn usage_line(command: &str, placeholders: &[&str]) -> clap::builder::StyledStr {
    let literal = STYLES.get_literal();
    let placeholder = STYLES.get_placeholder();
    let mut usage = clap::builder::StyledStr::new();
    usage.push_str(&format!("{literal}{command}{literal:#}"));
    for name in placeholders {
        usage.push_str(&format!(" {placeholder}[{name}]{placeholder:#}"));
    }
    usage
}

fn before_help() -> clap::builder::StyledStr {
    let name = STYLES.get_literal();
    let version_style = STYLES.get_context();
    let version = env!("CARGO_PKG_VERSION");
    let mut header = clap::builder::StyledStr::new();
    header.push_str(&format!(
        "{MANCER}\n{name}Mancer{name:#} version {version_style}{version}{version_style:#}"
    ));
    header
}

fn about() -> clap::builder::StyledStr {
    let name = STYLES.get_literal();
    let mut about = clap::builder::StyledStr::new();
    about.push_str(&format!(
        "{name}Mancer{name:#} is a tool for creating Mancer projects."
    ));
    about
}
