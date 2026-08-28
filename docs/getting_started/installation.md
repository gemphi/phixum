# Installation

Phixum is a Rust workspace. A stable Rust toolchain (1.78+) and a C linker are the only hard requirements.

## From Source

```bash
git clone https://github.com/phixum/phixum.git
cd phixum
cargo build --release --workspace
```

Release binaries land in `target/release/`. The primary entrypoint is the `phixum-node` binary, which orchestrates all runtime layers.

## Toolchain

```bash
rustup toolchain install stable
rustup component add clippy rustfmt
```

## Feature Flags

| Flag | Effect |
|------|--------|
| `ffi` | Builds the C-compatible FFI surface for embedding |
| `python` | Builds the PyO3 bindings for strategy research |
| `high-precision` | Switches financial math to 128-bit fixed point |

Build with flags via `cargo build --release --features "ffi python"`.

## Verifying the Build

```bash
cargo test --workspace
cargo run -p phixum-node -- --config config/node.toml --check
```

The `--check` flag validates configuration and adapter wiring without starting the event loop.

## Next Steps

- [Quickstart](./quickstart.md) — run a simulated options market-making node in minutes.
- [Architecture Overview](../architecture/overview.md) — the sixteen-layer system map.
