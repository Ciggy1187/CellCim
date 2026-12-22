# CellCim

CellCim is an open-source desktop app, written in Rust, for running cell simulations based on simulated versions of real DNA sequences.

## Status

CellCim is in early development. The engine can read run settings, produce reproducible random numbers, save and resume a run, and track where each constant came from. No simulation is implemented yet.

## Scope

CellCim is intended solely for beneficial cancer research. It is simulation software only. It is not medical advice, and it does not design biological material.

## Build and run

You need Rust. The version is pinned in `rust-toolchain.toml`.

```sh
cargo build --workspace
cargo run -p cellcim-cli -- --help
```

## Run settings

A run is described by a TOML file, such as [docs/example-settings.toml](docs/example-settings.toml). To check one:

```sh
cargo run -p cellcim-cli -- check docs/example-settings.toml
```

## Constants

Every constant is recorded in a TOML file with its unit and its source, or is marked as assumed or unparameterized. The format is described in `crates/cellcim-engine/src/constants.rs`. No constants have been added yet. To check a file and list its missing, assumed and unchecked values:

```sh
cargo run -p cellcim-cli -- constants <FILE>
```

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Layout

- `crates/cellcim-engine`: the library
- `crates/cellcim-cli`: the `cellcim` command
- `docs/abstractions.md`: the list of abstractions in the simulation

## License

Apache 2.0. See [LICENSE](LICENSE).
