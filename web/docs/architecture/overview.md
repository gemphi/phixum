---
sidebar_position: 1
id: overview
title: Architecture Overview
---

# Architecture Overview

phixum is built around a **lock-free, event-driven architecture** that prioritizes low-latency reads and safe concurrent access patterns.

## Design Philosophy

Three core principles guide phixum's architecture:

1. **Lock-Free Reads**: All hot-path reads use `ArcSwap` atomic snapshots - no mutex acquisition on the quote generation path
2. **Type Safety**: Move-VM inspired resource patterns prevent double-spend at compile time
3. **Scalability**: Kubernetes-native with horizontal pod autoscaling and stateless design

## System Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                         phixum System                           │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐     │
│  │   External   │    │   phixum     │    │   External   │     │
│  │   Exchanges  │◄──►│   Engine     │◄──►│   Storage    │     │
│  │  (Deribit)   │    │              │    │  (PostgreSQL)│     │
│  └──────────────┘    └──────┬───────┘    └──────────────┘     │
│                             │                                   │
│                    ┌────────┴────────┐                          │
│                    │   EventBus      │                          │
│                    │  (tokio::sync)  │                          │
│                    └────────┬────────┘                          │
│                             │                                   │
│        ┌────────────────────┼────────────────────┐             │
│        │                    │                    │              │
│        ▼                    ▼                    ▼              │
│  ┌──────────┐      ┌──────────┐      ┌──────────┐            │
│  │  gRPC    │      │  Risk    │      │  Shadow  │            │
│  │  Server  │      │  Gateway │      │   Mode   │            │
│  └──────────┘      └──────────┘      └──────────┘            │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

## Crate Structure

```
phixum/
├── crates/
│   ├── phixum-model/        # Core domain types (no deps)
│   ├── phixum-pricing/      # Black-Scholes, IV solver
│   ├── phixum-network/      # InfallibleMutex, ExchangeAdapter
│   ├── phixum-risk/         # RiskGateway, CollateralResource
│   ├── phixum-execution/    # OrderManager, MatchingEngine
│   ├── phixum-deribit/      # Deribit HTTP/WS adapter
│   ├── phixum-strategy/     # QuoteEngine, Block-STM Greeks
│   ├── phixum-persistence/  # PostgreSQL, HotStuff commit
│   ├── phixum-grpc/         # tonic gRPC server
│   ├── phixum-ml/           # RegimeClassifier, SpreadOptimiser
│   ├── phixum-research/     # Backtest CLI
│   └── phixum-node/         # Binary entry point
```

### Dependency Rules

- **No circular dependencies**: The graph is a directed acyclic graph (DAG)
- **phixum-model is the root**: All crates depend on it; it has no internal dependencies
- **Clear boundaries**: Each crate maps to a team ownership boundary

## Data Flow

### Quote Generation Path

```
Deribit WS ──► WS Receiver ──► EventBus ──► QuoteEngine
                                          │
                                          ├─► ArcSwap::load() ──► OptionChainSlice
                                          ├─► ArcSwap::load() ──► PortfolioGreeks
                                          │
                                          ▼
                                    RiskGateway
                                          │
                                          ├─► Validates limits
                                          │
                                          ▼
                                    OrderManager
                                          │
                                          ├─► Send via WS
                                          │
                                          ▼
                                    Deribit Execution
```

### Fill Persistence Path

```
Deribit WS ──► FillEvent ──► EventBus ──┬──► Persistence Task
                                       │     └─► HotStuff Commit ──► PostgreSQL
                                       │
                                       ├──► ChainManager
                                       │     └─► Update Greeks
                                       │
                                       └──► gRPC Server
                                             └─► Stream to clients
```

## Concurrency Model

### Lock-Free Reads with ArcSwap

```rust
// Writer (rare) - acquires lock
let mut new_state = compute_new_state();
shared_state.store(Arc::new(new_state)); // Atomic swap

// Reader (frequent) - no lock
let snapshot = shared_state.load(); // Atomic read
use_data(&snapshot); // Clone Arc, then read
```

**Benefits**:
- Readers: O(1) atomic pointer read - no cache contention
- Writers: O(1) atomic swap - no blocking readers
- Memory: Old Arc dropped when last reader releases it

### Task Topology

| Task | CPU | Priority | Channel | Purpose |
|------|-----|----------|---------|---------|
| WS Data | Core 0 | High | SPSC → EventBus | Receive market data |
| Quote Engine | Core 1 | High | SPSC 4096 | Generate quotes |
| WS Execution | Core 2 | Medium | broadcast | Send orders |
| Persistence | Any | Low | mpsc | Write to DB |
| gRPC Server | Any | Low | broadcast | API clients |
| ML Refresh | Any | Low | - | Update params |
| Shadow Mode | Any | Lowest | broadcast | Simulation |

## Key Design Decisions

### 1. f32 Hot Path for Greeks

**Decision**: Compute Greeks in f32, upcast to f64 for output.

**Rationale**:
- f32 SIMD is 2x wider than f64 on AVX2 (8 vs 4 lanes)
- `libm` f32 uses polynomial approximations - faster than f64 `erf`
- Error < 1e-4 relative - acceptable for quoting

**Trade-off**: Risk aggregation uses f64 `black_scholes_greeks_exact()` for precision.

### 2. Non-Copyable CollateralResource

**Decision**: `CollateralResource` has no `Clone`, `Copy`.

**Rationale**:
- Prevents accidental double-spend at compile time
- Move semantics enforce linear ownership
- Pattern drawn from Move-VM resources

### 3. SPSC Channels for Hot Path

**Decision**: Use `crossbeam::channel::bounded` (SPSC) between WS Data and Quote Engine.

**Rationale**:
- Single-producer, single-consumer eliminates lock contention
- Bounded (4096) provides backpressure
- Zero-allocation for message passing

### 4. Rayon for Parallel Greeks

**Decision**: Use `rayon::par_iter()` for portfolio Greeks.

**Rationale**:
- Work-stealing thread pool separate from Tokio async runtime
- CPU-bound work should not block async tasks
- Parallel reduction with `Add` trait is confluent (order-independent)

## Deployment Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         AWS Cloud                               │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌─────────────┐    ┌─────────────┐    ┌─────────────┐         │
│  │   Route 53  │    │  CloudFront │    │     WAF     │         │
│  └──────┬──────┘    └─────────────┘    └──────┬──────┘         │
│         │                                       │               │
│         ▼                                       ▼               │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │                    EKS Cluster                           │   │
│  │  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐   │   │
│  │  │phixum-1 │  │phixum-2 │  │phixum-3 │  │ HPA     │   │   │
│  │  │(active) │  │(active) │  │(warm)   │  │(2-10)   │   │   │
│  │  └────┬────┘  └────┬────┘  └────┬────┘  └─────────┘   │   │
│  │       └─────────────┴─────────────┘                     │   │
│  │                     │                                   │   │
│  │                     ▼                                   │   │
│  │              ┌─────────────┐                           │   │
│  │              │   ALB       │                           │   │
│  │              └──────┬──────┘                           │   │
│  └─────────────────────┼───────────────────────────────────┘   │
│                       │                                        │
│                       ▼                                        │
│              ┌─────────────────┐                               │
│              │   RDS Postgres  │                               │
│              │   (Multi-AZ)    │                               │
│              └─────────────────┘                               │
│                                                                 │
│  ┌─────────────────┐    ┌─────────────────┐                   │
│  │  Secrets Mgr    │    │  S3 (models)    │                   │
│  │  (API keys)     │    │  (registry)     │                   │
│  └─────────────────┘    └─────────────────┘                   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

## Next Steps

- [Crate Structure](./crates) - Detailed crate documentation
- [Data Flow](./data-flow) - Event and state management
- [Concurrency](./concurrency) - Lock-free patterns in detail
