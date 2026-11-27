# Versioning

Mancer uses semantic versioning. Given that it publishes core and supporting packages to multiple languages, it's important to keep good version discipline across the various crate and package boundaries.

The crates should share one minor version at all times. Patch versions on that line may differ; for example while `mancer` is at 0.2.1, `mancer-common` can be at 0.2.3, but may not go to 0.3.0 without the other related crates and packages getting bumped too.

This will change to major versioning semantics when things cross 1.0.0.

## Breaking changes

A breaking change should move every crate and package to the next minor version together, and the dependency pins in the project templates should then move with them.

## Version configuration

A not-necessarily-exhaustive list of places to look for version numbering:

- `version` in each crate's `Cargo.toml`
- `mancer-common` in the workspace `[workspace.dependencies]`
- `mancer-common` and `mancer-nyx` in `crates/mancer/templates/proxy/Cargo.toml.jinja`
- `mancer-rem` in `crates/mancer/templates/engine/Cargo.toml.jinja`
- `version` in `packages/morpheus/composer.json`
- `mancer/morpheus` in `crates/mancer/templates/server/composer.json.jinja`

N.B. The `version` of the generated `nyx`, `rem` and other core packages (found in the generated project's `/mancer` directory) is the project's own versioning and does not need to be updated except when necessary for in-framework updates later.

## Version dependencies

- The workspace `mancer-common` version need to be kept equal to the `mancer-common` package version.
- `mancer-nyx` and `mancer-rem` depend on `mancer-common`.
- The template requirements stay on the same minor line as the crates they name.
- The server template's `mancer/morpheus` requirement stays on the same minor line as Morpheus.

## A Note on Publishing Crates

`mancer-nyx` and `mancer-rem` depend on `mancer-common`. Cargo will publish either of them only after the required `mancer-common` version is already on crates.io.

## A Note on Publishing Packages

Packagist reads a git repository whose root is the package. `just publish::morpheus`, as an example, splits `packages/morpheus` and pushes that commit and a `v` tag to the `morpheus` remote. The tag is the published version. The Packagist username and token are read from `.packagist` in the repository root. That file is gitignored.
