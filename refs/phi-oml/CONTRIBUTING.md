# Contributing to phi-ml

## Build Instructions

Clone the repository and build with all features enabled:

```sh
cargo build --all-features
```

To build with only the default features (`gpu` + `quantum`):

```sh
cargo build
```

To build with a specific feature combination:

```sh
cargo build --no-default-features --features "training"
```

## Running Tests

Run the full test suite with all features:

```sh
cargo test --all-features
```

Run tests for a specific module:

```sh
cargo test --all-features phifly
cargo test --all-features venus
cargo test --all-features training
```

Run property-based tests (these may take longer due to randomized input generation):

```sh
cargo test --all-features property
```

## Code Style

This project enforces consistent code style via `rustfmt` and `clippy`.

**Format code:**

```sh
cargo fmt
```

**Run lints:**

```sh
cargo clippy --all-features -- -D warnings
```

**Generate documentation:**

```sh
cargo doc --no-deps --all-features
```

### Style Guidelines

- Types use `CamelCase`, functions use `snake_case`
- Builder methods consume and return `Self`
- Public enums are marked `#[non_exhaustive]`
- All public types, traits, and functions have rustdoc comments
- Error types use `thiserror` derives
- Feature-gated modules use `#[cfg(feature = "...")]`

## Project Structure

See [ARCHITECTURE.md](./ARCHITECTURE.md) for the full module layout and data flow diagrams.

## Pull Request Process

1. Ensure `cargo build --all-features` succeeds
2. Ensure `cargo test --all-features` passes
3. Ensure `cargo clippy --all-features -- -D warnings` reports no warnings
4. Ensure `cargo fmt -- --check` reports no formatting issues
5. Add tests for any new functionality
6. Update documentation if public API changes
