# phixum Architecture

**Document Purpose**: This document provides a comprehensive overview of the phixum trading engine architecture, architected on the [NautilusTrader](https://nautilustrader.io) event-driven paradigm. Includes crate dependency graph, data flow diagrams, concurrency model, and key design decisions.

## Table of Contents

1. [Crate Dependency Graph](#crate-dependency-graph)
2. [System Data Flow](#system-data-flow)
3. [Concurrency Model](#concurrency-model)
4. [Component Details](#component-details)
5. [Design Decisions](#design-decisions)
6. [Deployment Architecture](#deployment-architecture)

---

## Crate Dependency Graph

```text
                    ┌─────────────────┐
                    │  phixum-node    │  (Binary entry point)
                    └────────┬────────┘
                             ▼
        ┌────────────────────────────────────────────────┐
        │              phixum-strategy                   │
        │         (QuoteEngine, ChainManager)            │
        └───────────────────┬────────────────────────────┘
                            ▼
  ┌──────────────────────────────────────────────────────────┐
  │                 phixum-execution                         │
  │            (OrderManager, MatchingEngine)                │
  └─────────────────────────┬────────────────────────────────┘
                            ▼
┌──────────────────────────────────────────────────────────────┐
│                    phixum-pricing                            │
│           (BlackScholes, VolSurface, Greeks)                │
├──────────────────────────────────────────────────────────────┤
│                    phixum-risk                               │
│            (RiskGateway, CollateralPool)                    │
├──────────────────────────────────────────────────────────────┤
│                    phixum-portfolio                          │
│              (Portfolio, MarginEngine)                      │
├──────────────────────────────────────────────────────────────┤
│                    phixum-adapters                           │
│        (Deribit, OKX, Binance, Coinbase, etc.)              │
├──────────────────────────────────────────────────────────────┤
│                    phixum-network                            │
│          (EventBus, PriorityQueue, RingBuffer)              │
├──────────────────────────────────────────────────────────────┤
│                    phixum-data                               │
│           (OrderBook, DepthAggregator)                      │
├──────────────────────────────────────────────────────────────┤
│                    phixum-persistence                        │
│              (WAL, StateSnapshotter)                        │
└─────────────────────────────┬────────────────────────────────┘
                              ▼
         ┌──────────────────────────────────────┐
         │           phixum-model               │  (Shared vocabulary)
         │         No internal dependencies     │
         └──────────────────────────────────────┘
```

### Dependency Rules

1. **No circular dependencies**: The dependency graph is a DAG
2. **phixum-model is the root**: All crates depend on it; it has no internal deps
3. **Layer separation**:
   - **Domain layer** (`phixum-model`): Types, no I/O
   - **Service layer** (`pricing`, `risk`, `execution`): Business logic
   - **Adapter layer** (`deribit`, `network`): External systems
   - **Presentation layer** (`grpc`): API surface
   - **Application layer** (`node`, `strategy`): Orchestration

---

## System Data Flow

### Trading Loop

```
┌──────────────┐     WebSocket      ┌──────────────┐
│   Deribit    │◄──────────────────►│phixum-deribit│
│   Exchange   │   (JSON-RPC v2)    │   Adapter    │
└──────────────┘                    └──────┬───────┘
                                           │
                    TickEvent              │
           ┌───────────────────────────────┘
           │
           ▼
    ┌──────────────┐    crossbeam SPSC   ┌──────────────┐
    │   EventBus   │◄────────────────────│ QuoteEngine  │
    │  (bounded)   │    capacity 4096    │              │
    └───────┬──────┘                     └──────┬───────┘
            │                                  │
            │ TickEvent                        │ ArcSwap::load()
            │                                  │
            ▼                                  ▼
    ┌──────────────┐                    ┌──────────────┐
    │ OptionChain  │                    │ Portfolio    │
    │   Manager    │                    │   Greeks     │
    │              │                    │              │
    │ ArcSwap::    │                    │ Block-STM    │
    │ store()      │                    │ parallel     │
    └───────┬──────┘                    └──────┬───────┘
            │                                  │
            │                                  │ validated order
            │ GreeksUpdate                     │
            ▼                                  ▼
    ┌──────────────┐                    ┌──────────────┐
    │  phixum-grpc │                    │  RiskGateway │
    │   (gRPC)     │                    │              │
    └──────────────┘                    └──────┬───────┘
                                               │
                           ┌───────────────────┘
                           │
                           ▼
                   ┌──────────────┐
                   │ OrderManager │
                   │              │
                   │ Inflight     │
                   │ MatchingCore │
                   └──────┬───────┘
                          │
              FillEvent   │
                 ┌────────┘
                 │
                 ▼
         ┌──────────────┐
         │phixum-persist  │
         │  HotStuff     │
         │   Commit      │
         └──────┬───────┘
                │
                │ sqlx async
                ▼
         ┌──────────────┐
         │  PostgreSQL  │
         │   (RDS)      │
         └──────────────┘
```

### Key Data Types Flow

| Stage | Type | Producer | Consumer |
|-------|------|----------|----------|
| Market data | `TickEvent` | `deribit::WebSocket` | `strategy::QuoteEngine` |
| Quotes | `QuoteUpdate` | `QuoteEngine` | `grpc::Server` |
| Orders | `OrderRequest` | `QuoteEngine` | `risk::RiskGateway` |
| Risk | `RiskValidated` | `RiskGateway` | `execution::OrderManager` |
| Fills | `FillEvent` | `OrderManager` | `persistence::Repository` |
| Greeks | `PortfolioGreeks` | `OptionChainManager` | `grpc::Server`, `risk::RiskGateway` |

---

## Concurrency Model

### Lock-Free Read Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Writer Thread                             │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐   │
│  │ Update state │───►│ ArcSwap::    │───►│ Old snapshot │   │
│  │ (locked)     │    │ store(new)   │    │ (dropped)    │   │
│  └──────────────┘    └──────────────┘    └──────────────┘   │
└─────────────────────────────────────────────────────────────┘
                              │
                              │ atomic pointer swap
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    Reader Threads (N)                        │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐   │
│  │ ArcSwap::    │───►│ Clone Arc    │───►│ Read data    │   │
│  │ load()       │    │ (atomic)     │    │ (no lock)    │   │
│  └──────────────┘    └──────────────┘    └──────────────┘   │
│                                                              │
│  No mutex acquisition on read path — O(1) atomic operations  │
└─────────────────────────────────────────────────────────────┘
```

### Tokio Task Topology

| Task | CPU Pin | Priority | Channel | Purpose |
|------|---------|----------|---------|---------|
| **WS Data** | Core 0 | High | SPSC → EventBus | Receive market data from Deribit |
| **Quote Engine** | Core 1 | High | SPSC 4096 | Generate quotes, compute Greeks |
| **WS Execution** | Core 2 | Medium | broadcast | Send orders, receive fills |
| **Persistence** | — | Low | mpsc | Write to PostgreSQL |
| **gRPC Server** | — | Low | broadcast | Serve external API |
| **Instrument Refresh** | — | Low | — | Hourly instrument list refresh |
| **ML Refresh** | — | Low | — | Hourly strategy params update |
| **Shadow Mode** | — | Lowest | broadcast | Parallel simulation |

### EventBus Topology

```
                    ┌─────────────┐
                    │  EventBus   │
                    │  (tokio)    │
                    └──────┬──────┘
                           │
           ┌───────────────┼───────────────┐
           │               │               │
           ▼               ▼               ▼
    ┌─────────────┐ ┌─────────────┐ ┌─────────────┐
    │ QuoteEngine │ │ ShadowMode  │ │ ChainManager│
    └─────────────┘ └─────────────┘ └─────────────┘

                    ┌─────────────┐
                    │  EventBus   │
                    └──────┬──────┘
                           │
           ┌───────────────┼───────────────┐
           │               │               │
           ▼               ▼               ▼
    ┌─────────────┐ ┌─────────────┐ ┌─────────────┐
    │Persistence  │ │ChainManager │ │   gRPC      │
    └─────────────┘ └─────────────┘ └─────────────┘
```

---

## Component Details

### phixum-model

**Responsibility**: Core domain types with no external dependencies beyond `serde`, `rust_decimal`, `chrono`.

**Key Types**:
- `OptionGreekValues` — delta, gamma, vega, theta, rho
- `BlackScholesGreeksResult` — price, vol, delta, gamma, vega, theta, itm_prob
- `GreeksData` — per-instrument Greeks with context
- `PortfolioGreeks` — aggregated net Greeks
- `OptionChainSlice` — point-in-time option chain
- `CryptoOption` — instrument metadata
- `FillEvent`, `OrderRequest` — execution events

**Rationale**: Drawn from `nautilus-model`. Shared vocabulary prevents type duplication across crates.

### phixum-pricing

**Responsibility**: Pure functions for Black-Scholes pricing and IV solving. No I/O, no locks.

**Key Types**:
- `BlackScholesReal` — generic trait for f32/f64 computation
- `compute_greeks::<T>()` — generic Greeks computation
- `imply_vol()` — full convergence IV solver
- `refine_vol_and_greeks()` — single-step Halley refinement

**Performance**: f32 hot-path is ~4x faster than f64 with <1e-4 price error.

**Rationale**: Drawn from `nautilus-model/black_scholes.rs`. Separating pricing logic enables testing without I/O mocking.

### phixum-network

**Responsibility**: Infrastructure primitives and exchange adapter trait.

**Key Types**:
- `InfallibleMutex<T>` — panics on poison rather than propagating
- `InfallibleRwLock<T>` — same for read-write locks
- `PriorityQueue<T>` — BinaryHeap-backed with u32 priority
- `ExchangeAdapter` — async trait for exchange connectors
- `MarketDataTick` — ticker, DVOL, instrument list events

**Rationale**: Drawn from `diem-infallible`. Poisoned locks in a trading system indicate unrecoverable state; panic and restart is safer.

### phixum-risk

**Responsibility**: Risk gateway, position limits, and collateral management.

**Key Types**:
- `CollateralResource` — non-copyable resource (Move-VM pattern)
- `RiskLimits` — max delta, vega, notional, open orders per instrument
- `RiskRejection` — structured rejection reasons
- `RiskGateway` — validation with `InfallibleRwLock<PortfolioGreeks>`

**Invariants**:
- `CollateralResource` has no `Clone`, `Copy` — prevents double-spend
- Limits are checked in order: notional → delta → vega → open orders → collateral

**Rationale**: Drawn from Move-VM resource semantics. Non-copyable types enforce linear ownership at compile time.

### phixum-execution

**Responsibility**: Order lifecycle management, position tracking, fill handling.

**Key Types**:
- `OrderManager` — open orders, positions, adapter coordination
- `InMemoryMatchingCore` — BTreeMap + SmallVec order book
- `InMemoryMatchingEngine` — latency-modeled simulation engine
- `SandboxExecutionClient` — paper trading implementation
- `LatencyModel` — pluggable latency simulation

**Rationale**: Drawn from `nautilus-model/execution`. Separating matching core from engine enables both live and simulated trading with identical engine code.

### phixum-deribit

**Responsibility**: Deribit exchange adapter implementation.

**Key Types**:
- `DeribitAdapter` — implements `ExchangeAdapter` trait
- `DeribitConfig` — environment-specific URLs
- `WebSocketConnection` — tokio-tungstenite wrapper
- `HttpClient` — reqwest-based REST client

**Features**:
- WebSocket ticker subscription with automatic reconnection
- HTTP instrument list refresh every 60 minutes
- DVOL index subscription for regime classification
- JSON-RPC v2 over WebSocket for order execution

### phixum-strategy

**Responsibility**: Quote generation, option chain management, portfolio Greeks.

**Key Types**:
- `QuoteEngine` — generates bid/ask from mid-IV + half-spread
- `OptionChainManager` — maintains `OptionChainSlice` per expiry
- `VolSurfaceManager` — IV surface via bilinear interpolation
- `BlockStmGreeks` — parallel portfolio Greeks via Rayon
- `DeltaHedger`, `CircuitBreaker` — risk controls

**Concurrency**:
- `QuoteEngine` reads `OptionChainSlice` and `PortfolioGreeks` via `ArcSwap::load()` — lock-free
- Greeks computation uses Rayon parallel iterator — separate thread pool from Tokio

**Rationale**: Block-STM pattern from Diem. Parallel reduction with confluence (order-independent) guarantees correctness.

### phixum-persistence

**Responsibility**: PostgreSQL persistence with three-phase commit.

**Key Types**:
- `PendingFill` — staging record for in-flight fills
- `FillRepository` — committed fills query interface
- `WalBuffer` — write-ahead log for crash recovery
- `HotStuffCommit` — three-phase commit state machine

**Pattern**:
1. Write fill to `pending_fills` table (WAL)
2. Confirm with exchange (ack)
3. Move to `fills` table (commit)

**Rationale**: Drawn from DiemBFT/HotStuff. In single-node deployment, three-phase commit prevents fill loss on crash.

### phixum-grpc

**Responsibility**: tonic gRPC server for external API.

**Key Types**:
- `PHIXUMService` — implements protobuf service
- `PortfolioGreeksStream` — server-streaming Greeks updates
- `QuoteStream` — server-streaming quote updates

**Protocol**: Binary protobuf over HTTP/2. Server-streaming RPCs for push-based market data.

### phixum-ml

**Responsibility**: Machine learning components for strategy optimization.

**Key Types**:
- `RegimeClassifier` — classifies LowVol/MedVol/HighVol from DVOL
- `SpreadOptimiser` — predicts optimal half-spread
- `ModelRegistry` — S3-backed model version storage
- `ShadowMode` — parallel simulation without order submission

**Flow**: Train → Evaluate (Sharpe) → Promote if >5% improvement.

### phixum-node

**Responsibility**: Binary entry point, system wiring, graceful shutdown.

**Startup Sequence**:
1. Load config from TOML + environment variables
2. Validate config — return structured error if invalid
3. Initialize EventBus
4. Spawn tokio tasks (WS Data, Quote Engine, gRPC Server, etc.)
5. Wait for shutdown signal (SIGTERM)
6. Graceful shutdown — drain channels, persist pending fills

---

## Design Decisions

### 1. Lock-Free Reads via ArcSwap

**Decision**: Use `ArcSwap<T>` for all frequently-read shared state.

**Rationale**:
- Readers: `ArcSwap::load()` is O(1) atomic pointer read — no lock
- Writers: `ArcSwap::store()` swaps pointer atomically — readers see old or new, never partial
- Drop of old `Arc` is deferred — no blocking in writer path

**Trade-off**: Higher memory usage (two copies during swap). Acceptable for trading latency.

### 2. f32 Hot Path for Greeks

**Decision**: Compute Greeks in f32, upcast to f64 for output.

**Rationale**:
- f32 SIMD is 2x wider than f64 on AVX2 (8 vs 4 lanes)
- `libm` f32 functions use polynomial approximations — faster than f64 `erf`
- Error < 1e-4 relative — acceptable for quoting, not for risk

**Mitigation**: `black_scholes_greeks_exact()` uses f64 for risk aggregation.

### 3. Non-Copyable CollateralResource

**Decision**: `CollateralResource` has no `Clone`, `Copy`.

**Rationale**:
- Prevents accidental double-spend at compile time
- Move semantics enforce linear ownership
- Pattern drawn from Move-VM resources

**Trade-off**: Cannot store in multiple places. Mitigated by `Arc<CollateralResource>` for shared ownership.

### 4. SPSC Channels for Hot Path

**Decision**: Use `crossbeam::channel::bounded` (SPSC) between WS Data and Quote Engine.

**Rationale**:
- Single-producer, single-consumer eliminates lock contention
- Bounded (4096) provides backpressure — slow consumer drops old ticks, not new
- Zero-allocation for message passing

**Trade-off**: Channel capacity limits burst tolerance. 4096 ticks ≈ 40 seconds at 100 ticks/sec.

### 5. Rayon for Parallel Greeks

**Decision**: Use `rayon::par_iter()` for portfolio Greeks computation.

**Rationale**:
- Work-stealing thread pool separate from Tokio async runtime
- No `await` points in math — CPU-bound work should not block async tasks
- Parallel reduction with `Add` trait is confluent (order-independent)

**Trade-off**: Thread pool startup cost. Mitigated by keeping pool warm.

### 6. Three-Phase Commit for Fills

**Decision**: Fill persistence uses `pending → confirmed → committed` states.

**Rationale**:
- Crash after phase 1 (pending): replay WAL on startup
- Crash after phase 2 (confirmed): move to committed on recovery
- Crash after phase 3 (committed): already persisted

**Trade-off**: Higher latency (3 DB writes vs 1). Mitigated by async batching.

---

## Deployment Architecture

### AWS Infrastructure

```
┌─────────────────────────────────────────────────────────────┐
│                        AWS Cloud                             │
│                                                              │
│  ┌─────────────────┐    ┌─────────────────┐                │
│  │   Route 53      │    │   CloudFront    │                │
│  │   (DNS)         │    │   (CDN)         │                │
│  └────────┬────────┘    └─────────────────┘                │
│           │                                                  │
│           ▼                                                  │
│  ┌─────────────────┐    ┌─────────────────┐                │
│  │   WAF / ALB     │────►│   EKS Cluster   │                │
│  │   (L7 rules)    │    │   (t3.xlarge)   │                │
│  └─────────────────┘    └────────┬────────┘                │
│                                 │                           │
│                    ┌────────────┼────────────┐             │
│                    │            │            │              │
│                    ▼            ▼            ▼              │
│              ┌─────────┐  ┌─────────┐  ┌─────────┐        │
│              │phixum   │  │phixum   │  │phixum   │        │
│              │pod-1    │  │pod-2    │  │pod-3    │        │
│              │(active) │  │(active) │  │(warm)   │        │
│              └────┬────┘  └────┬────┘  └────┬────┘        │
│                   │            │            │               │
│                   └────────────┼────────────┘               │
│                              │                              │
│                              ▼                              │
│  ┌─────────────────┐    ┌─────────────────┐                │
│  │   RDS Postgres  │◄───│   ElastiCache   │                │
│  │   (Multi-AZ)    │    │   Redis (opt)   │                │
│  └─────────────────┘    └─────────────────┘                │
│                                                              │
│  ┌─────────────────┐    ┌─────────────────┐                │
│  │   Secrets Mgr   │    │   S3 (models)   │                │
│  │   (API keys)    │    │   (registry)    │                │
│  └─────────────────┘    └─────────────────┘                │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

### Network Security

| Layer | Control |
|-------|---------|
| VPC | Private subnets for pods, RDS; public subnets for ALB |
| Security Groups | Egress allow all; ingress only from VPC CIDR |
| Network Policy | K8s NetworkPolicy restricts pod-to-pod traffic |
| Secrets | AWS Secrets Manager for API keys, DB passwords |
| IAM | IRSA roles — pods get scoped credentials via OIDC |

### High Availability

| Component | Strategy |
|-----------|----------|
| EKS | 3+ nodes across 2 AZs, managed node groups with auto-repair |
| RDS | Multi-AZ with automatic failover |
| Application | HPA scales 2-10 pods; PDB ensures min 1 available |
| Deployment | Rolling update with 25% max surge |

---

## References

- **Facebook/Diem**: [diem/diem](https://github.com/diem/diem) — Block-STM, diem-infallible, HotStuff
- **NautilusTrader**: [nautechsystems/nautilus_trader](https://github.com/nautechsystems/nautilus_trader) — Greeks types, Black-Scholes, execution model
- **AWS Well-Architected**: [AWS Framework](https://docs.aws.amazon.com/wellarchitected/latest/framework/welcome.html) — Infrastructure patterns

---

**Document Version**: 0.1.0  
**Last Updated**: 2024-05-27  
**Author**: phixum Engineering Team
