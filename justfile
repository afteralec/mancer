# Mancer commands. Run `just` to list them.

mod local "just/local.justfile"
mod publish "just/publish.justfile"

default:
    @just --list --list-submodules

# Run the mancer CLI.
mancer *args:
    cargo run -p mancer -- {{ args }}
