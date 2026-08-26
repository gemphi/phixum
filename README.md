# phixum

[![CI](https://github.com/phixum/phixum/workflows/CI/badge.svg)](https://github.com/phixum/phixum/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**phixum** is a production-grade, high-performance Rust-native options trading engine architected on the NautilusTrader event-driven paradigm for systematic options market making, cross-venue arbitrage, and quantitative portfolio management.

---

## 1. 16-Layer Modular Architecture

```text
                                  ┌───────────────────────────────┐
                                  │   Layer 16: Application & CLI │
                                  └───────────────┬───────────────┘
                                                  ▼
                               ┌─────────────────────────────────────┐
                               │ Layer 15: Quantitative Strategies   │
                               └──────────────────┬──────────────────┘
                                                  ▼
                         ┌─────────────────────────────────────────────────┐
                         │   Layer 14: Execution & Algorithmic Orders      │
                         └────────────────────────┬────────────────────────┘
                                                  ▼
                    ┌───────────────────────────────────────────────────────────┐
                    │       Layer 13: Real-Time Risk & Collateral Pools         │
                    └─────────────────────────────┬─────────────────────────────┘
                                                  ▼
               ┌─────────────────────────────────────────────────────────────────────┐
               │         Layer 12: Options Pricing, Vol Surface & Block Greeks       │
               └──────────────────────────────────┬──────────────────────────────────┘
                                                  ▼
          ┌───────────────────────────────────────────────────────────────────────────────┐
          │               Layer 11: Machine Learning & Adaptive Calibration               │
          └───────────────────────────────────────┬───────────────────────────────────────┘
                                                  ▼
     ┌─────────────────────────────────────────────────────────────────────────────────────────┐
     │                     Layer 10: Portfolio Management & Margin Engine                      │
     └────────────────────────────────────────────┬────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                           Layer 09: Quantitative Risk & Performance Analytics                     │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 08: Event-Driven Backtesting & Historical Simulation                  │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 07: Statistical Indicators & Signal Generators                        │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 06: Exchange Adapters & Protocol Drivers (Deribit, etc.)                  │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 05: High-Performance gRPC & WebSocket Transport                       │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 04: Market Data Pipeline & L2/L3 Order Book Engine                    │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 03: Write-Ahead Log (WAL) Persistence & Deterministic Replay              │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 02: Zero-Lock Event Bus & Priority Ring-Buffer Network                    │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 01: Core Domain Model, Types & Memory Foundations                         │
└───────────────────────────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Core Capabilities

- **Real-Time Black-Scholes Pricing & Exact Greeks**: Dual-precision $f32$ hot-path with $f64$ analytical derivatives ($\Delta, \Gamma, \mathcal{V}, \Theta, \rho$) and dual-number forward-mode autodiff.
- **Arbitrage-Free Volatility Surfaces**: Breeden-Litzenberger risk-neutral density verification ($p(K) \ge 0$) and calendar monotonicity enforcement.
- **Block-STM Parallel Greeks Engine**: Multi-threaded portfolio Greeks reduction across worker cores via Rayon.
- **Lock-Free Event-Driven Network**: Priority ring-buffer message queues, `ArcSwap` concurrent snapshots, and zero-allocation message routing.
- **Move-Inspired Linear Collateral Protection**: Affine non-copyable `CollateralResource` typestates preventing double-spend and collateral leakage.
- **Multi-Exchange Connectivity**: High-throughput gateway adapters for Deribit, OKX, and Binance.
- **Institutional Role Framework**: Complete architecture mapping across [**16 Specialized Trading & Engineering Roles**](./docs/roles/README.md).

---

## 3. Quick Start

```bash
# Clone the repository
git clone https://github.com/gemphi/phixum.git
cd phixum

# Build all workspace crates
cargo build --release

# Run comprehensive workspace test suite
cargo test --workspace

# Launch the production trading node
cargo run --release --bin phixum-node
```

---

## 4. Documentation

Comprehensive documentation is available in the [`docs/`](./docs/) directory:
- [**16 Institutional Roles & Responsibilities**](./docs/roles/README.md)
- [**System Architecture & Data Flows**](./docs/ARCHITECTURE.md)
- [**API Reference**](./docs/API.md)
- [**Structural Hierarchy Tree**](./docs/TREE.MD)
