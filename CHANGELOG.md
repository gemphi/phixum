# Changelog

All notable changes to the `phixum` workspace are documented here.

## [0.2.0] - 2026-08-25

### Added
- Formalized Chapter 14 Deep Learning specifications in `specs/` (SPEC-001 through SPEC-008).
- 64-Task implementation roadmap across 8 core cognitive pillars.
- Parameter structs `FillParams` and `GreeksDataParams` for zero-warning compiler & Clippy compliance without `allow` bypasses.
- Move linear resource `CollateralResource` formalization and dual-cognition invariant checks.
- Type aliases `BookSnapshot` and `PriceLevelSnapshot`.

### Changed
- Workspace version bumped to `0.2.0`.
- All crates updated to clean Rust 2021 idioms with zero Clippy warnings (`-D warnings`).
- Git author standardized across all commits to `bdizha <bdizha@gmail.com>`.

## [0.1.0] - 2026-08-25
- Initial release of 22 Phixum crates and architecture.
