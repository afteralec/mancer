set working-directory := ".."

# Publish the mancer crate. Extra args go to cargo publish, for example `just publish::mancer --dry-run`.
mancer *args:
    cargo publish -p mancer {{ args }}

# Publish the mancer-common crate. Extra args go to cargo publish, for example `just publish::common --dry-run`.
common *args:
    cargo publish -p mancer-common {{ args }}

# Publish the mancer-nyx crate. Extra args go to cargo publish, for example `just publish::nyx --dry-run`.
nyx *args:
    cargo publish -p mancer-nyx {{ args }}

# Publish the mancer-rem crate. Extra args go to cargo publish, for example `just publish::rem --dry-run`.
rem *args:
    cargo publish -p mancer-rem {{ args }}
