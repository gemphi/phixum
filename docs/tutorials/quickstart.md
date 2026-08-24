# Quick Start Guide

This guide walks you through building, configuring, and running your first PHIXUM options quoting daemon and running historical simulations.

---

## 1. Prerequisites

- **Rust**: Version 1.80+ (`rustup update stable`)
- **Cargo**: Stable toolchain
- **Python**: (Optional) Version 3.10+ for Python strategy research

---

## 2. Running Workspace Unit Tests

Verify the entire workspace across all 23 crates with zero warnings or failures:

```bash
cargo test --workspace
```

---

## 3. Running Quantitative Examples

PHIXUM includes 14 executable examples in `crates/phixum-examples`:

```bash
# Run Options Delta Neutral Hedger
cargo run -p phixum-examples --bin example_10_options_delta_hedge

# Run Crypto EMA Cross Backtest
cargo run -p phixum-examples --bin example_08_crypto_ema_cross

# Run DEX TWAP Order Slicer
cargo run -p phixum-examples --bin example_11_hyperliquid_twap

# Run BitMEX Grid Order Quoter
cargo run -p phixum-examples --bin example_14_bitmex_grid_market_maker
```

---

## 4. Running the Main Trading Daemon

```bash
cargo run --release --bin phixum-node
```

---

## 5. Next Steps

- Explore [System Architecture](../concepts/architecture.md)
- Learn about [Linear Collateral Safety](../concepts/move_collateral.md)
- Build a [Delta-Neutral Options Market Maker](delta_neutral_quoter.md)
