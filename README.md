# CellCim

CellCim is an open-source desktop app, written in Rust, for running cell simulations based on simulated versions of real DNA sequences.

## Status

CellCim is in early development. Only the project skeleton exists, and no simulation is implemented yet.

## Scope

CellCim is intended solely for beneficial cancer research. It is simulation software only. It is not medical advice, and it does not design biological material.

## Build and run

You need Rust. The version is pinned in `rust-toolchain.toml`.

```sh
cargo build --workspace
cargo run -p cellcim-cli -- --help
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
