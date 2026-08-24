---
sidebar_position: 2
id: crates
title: Crate Structure
---

# Crate Structure

phixum is organized into 12 crates following the Diem workspace pattern. Each crate has a clear responsibility and ownership boundary.

## Crate Overview

| Crate | Responsibility | Dependencies | Team |
|-------|----------------|--------------|------|
| `phixum-model` | Domain types | None (root) | Core |
| `phixum-pricing` | Black-Scholes engine | model | Quant |
| `phixum-network` | Infrastructure primitives | model | Platform |
| `phixum-risk` | Risk management | model, network | Risk |
| `phixum-execution` | Order management | model, risk | Execution |
| `phixum-deribit` | Deribit adapter | model, network | Integration |
| `phixum-strategy` | Quote generation | pricing, model, risk, ml | Strategy |
| `phixum-persistence` | Data persistence | model | Platform |
| `phixum-grpc` | gRPC API | model | API |
| `phixum-ml` | Machine learning | model, persistence | ML |
| `phixum-research` | Backtesting CLI | ml, pricing, model | Quant |
| `phixum-node` | Binary entry point | all | Core |

## Dependency Graph

```
phixum-node
  ├── phixum-strategy
  │     ├── phixum-pricing
  │     ├── phixum-model
  │     ├── phixum-risk
  │     └── phixum-ml
  ├── phixum-execution
  │     ├── phixum-model
  │     └── phixum-risk
  ├── phixum-deribit
  │     ├── phixum-network
  │     └── phixum-model
  ├── phixum-persistence
  │     └── phixum-model
  ├── phixum-grpc
  │     └── phixum-model
  └── phixum-ml
        ├── phixum-model
        └── phixum-persistence

phixum-research (standalone)
  ├── phixum-ml
  ├── phixum-pricing
  └── phixum-model
```

**Rule**: No circular dependencies. `phixum-model` is the only crate with zero internal dependencies.

## phixum-model

**Purpose**: Core domain types shared across all crates.

**Key Types**:
- `CryptoOption` - Instrument metadata
- `OptionGreekValues` - Greeks (delta, gamma, vega, theta, rho)
- `PortfolioGreeks` - Aggregated portfolio Greeks
- `OptionChainSlice` - Point-in-time option chain
- `FillEvent`, `OrderRequest` - Execution events

**Design**: No external dependencies beyond `serde`, `rust_decimal`, `chrono`. This is the shared vocabulary.

## phixum-pricing

**Purpose**: Black-Scholes computation and implied volatility.

**Key Components**:
- `BlackScholesReal` trait - generic f32/f64 computation
- `compute_greeks::<T>()` - generic Greeks
- `imply_vol()` - full convergence IV solver
- `refine_vol_and_greeks()` - single-step refinement

**Performance**: f32 hot-path is ~4x faster than f64.

## phixum-network

**Purpose**: Infrastructure primitives and exchange adapter trait.

**Key Components**:
- `InfallibleMutex<T>` - panics on poison
- `InfallibleRwLock<T>` - read-write variant
- `PriorityQueue<T>` - BTreeMap-backed
- `ExchangeAdapter` - async trait for exchanges
- `MarketDataTick` - ticker, DVOL events

**Rationale**: Drawn from `diem-infallible`. Poisoned locks indicate unrecoverable state.

## phixum-risk

**Purpose**: Risk gateway, position limits, collateral management.

**Key Components**:
- `CollateralResource` - non-copyable resource (Move-VM pattern)
- `RiskLimits` - delta, vega, notional limits
- `RiskGateway` - validation with `InfallibleRwLock`

**Invariant**: `CollateralResource` has no `Clone`, `Copy`.

## phixum-execution

**Purpose**: Order lifecycle, position tracking, fill handling.

**Key Components**:
- `OrderManager` - open orders, positions
- `InMemoryMatchingCore` - BTreeMap order book
- `InMemoryMatchingEngine` - latency-modeled engine
- `SandboxExecutionClient` - paper trading
- `LatencyModel` - pluggable latency simulation

## phixum-deribit

**Purpose**: Deribit exchange adapter.

**Key Components**:
- `DeribitAdapter` - implements `ExchangeAdapter`
- `DeribitConfig` - environment URLs
- `WebSocketConnection` - tokio-tungstenite
- `HttpClient` - reqwest REST client

**Features**:
- Auto-reconnection
- Hourly instrument refresh
- DVOL subscription
- JSON-RPC v2 execution

## phixum-strategy

**Purpose**: Quote generation and portfolio Greeks.

**Key Components**:
- `QuoteEngine` - generates bid/ask
- `OptionChainManager` - maintains chain slices
- `VolSurfaceManager` - IV interpolation
- `BlockStmGreeks` - parallel portfolio Greeks
- `DeltaHedger`, `CircuitBreaker` - risk controls

**Concurrency**: Lock-free reads via `ArcSwap`.

## phixum-persistence

**Purpose**: PostgreSQL persistence with three-phase commit.

**Key Components**:
- `PendingFill` - staging record
- `FillRepository` - query interface
- `WalBuffer` - write-ahead log
- `HotStuffCommit` - three-phase commit

**Pattern**: pending → confirmed → committed.

## phixum-grpc

**Purpose**: tonic gRPC server.

**Services**:
- `PortfolioService` - Greeks streaming
- `QuoteService` - quote streaming
- `TradingService` - order management

## phixum-ml

**Purpose**: Machine learning components.

**Key Components**:
- `RegimeClassifier` - LowVol/MedVol/HighVol
- `SpreadOptimiser` - predicts half-spread
- `ModelRegistry` - S3-backed versioning
- `ShadowMode` - parallel simulation

## phixum-research

**Purpose**: CLI for backtesting and model training.

**Commands**:
- `backtest` - historical replay
- `train` - model training
- `evaluate` - Sharpe computation
- `promote` - model promotion

## phixum-node

**Purpose**: Binary entry point.

**Startup Sequence**:
1. Load config (TOML + env vars)
2. Validate config
3. Initialize EventBus
4. Spawn Tokio tasks
5. Wait for shutdown signal
6. Graceful shutdown
