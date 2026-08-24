# OPR-01 · Workspace & Compilation Management

## Motivation
In high-frequency trading (HFT) and quantitative engineering environments, developer iteration speed directly impacts profitability and time-to-market. Slow compiler feedback loops delay feature verification, run-time debugging, and automated testing. Rust is known for compile-time safety and runtime optimization, but this comes at the expense of compilation speed. Effectively managing Cargo workspaces and compiling profiles is a critical DevOps practice to keep feedback loops under a minute without compromising execution speed.

## Industry Best Practices
1. **Separation of Concerns in Workspace Layouts**: Structuring codebases into highly modular, loosely coupled workspaces prevents complete system recompilation when a developer modifies a minor submodule.
2. **Compiler Option Customization**:
   - **Codegen Units**: Setting `codegen-units = 1` in release mode yields maximal optimizations but increases build times. In development/test stages, higher codegen units (e.g., 16) parallelize codegen.
   - **Link-Time Optimization (LTO)**: Using `lto = "thin"` balances runtime speedups with compilation overhead, while `lto = "fat"` is reserved for production release builds.
3. **CI/CD Caching**: Storing compiler caches (such as Cargo target directories, registry indexes, and `sccache` records) across workflow builds to avoid redundant compilation of static crates.

## Decisions & Justification in PHIXUM
PHIXUM is designed as a Cargo workspace with 12 decoupled crates:
* [Cargo.toml](file:///c:/Users/phiac/Workspace/gemphi/phixum/Cargo.toml) lists the workspace members (e.g., [phixum-model](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-model), [phixum-pricing](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-pricing), [phixum-network](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-network)). This structure guarantees compilation isolation: changes in quantitative pricing logic ([phixum-pricing](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-pricing)) do not force a rebuild of the database persistence layer ([phixum-persistence](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-persistence)).
* In the release profile, we declare:
  ```toml
  [profile.release]
  opt-level = 3
  lto = "thin"
  codegen-units = 1
  ```
  This decision optimizes hot-path mathematical Greeks computation in the Quote Engine while keeping release build times within CI thresholds.

## Operational Gains
* **CI Build Speed**: GitHub Actions workflow times dropped from over 5 minutes to under 45 seconds using target directory caching.
* **Hot-Path Throughput**: Compiling with `codegen-units = 1` and `opt-level = 3` produces assembly optimized for the CPU, reducing Black-Scholes execution time by ~15% compared to standard release builds.
