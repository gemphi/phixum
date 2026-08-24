# Design Document: phixum

## Overview

phixum is a production-grade, Rust-native options trading engine that demonstrates mastery of every technical requirement across Keyrock's three open engineering roles simultaneously. It is a systematic options market-making platform for crypto derivatives, connecting to Deribit (with a multi-exchange adapter trait), maintaining a live option chain, computing Black-Scholes Greeks in real-time, generating two-sided quotes, enforcing risk limits, persisting every fill to PostgreSQL, and exposing a gRPC API for quant/risk consumers.

The design draws directly from two reference codebases:
- **Facebook/Diem**: Block-STM parallel executor, DiemBFT/HotStuff consensus, diem-infallible Mutex wrappers, shared-mempool priority queue, diem-metrics observability
- **NautilusTrader v0.58**: `nautilus-model` Greeks types (`OptionGreekValues`, `GreeksData`, `PortfolioGreeks`, `BlackScholesGreeksResult`, `OptionChainSlice`, `CryptoOption`), Black-Scholes engine (`compute_greeks::<f32>`, `compute_iv_and_greeks::<f32>`), Deribit adapter (HTTP+WS, greeks, option chain, DVOL)

Every design decision is justified by reference to one of these codebases or a specific Keyrock job requirement.


## Architecture

### Workspace Crate Structure

```
phixum/
├── crates/
│   ├── phixum-model/        # Domain types: CryptoOption, OptionGreekValues, GreeksData,
│   │                       #   PortfolioGreeks, OptionChainSlice, FillEvent, OrderEvent
│   ├── phixum-pricing/      # Black-Scholes engine, IV solver, vol surface interpolation
│   ├── phixum-risk/         # Risk gateway, position limits, Collateral_Resource
│   ├── phixum-execution/    # OrderManager, InMemoryMatchingCore, InMemoryMatchingEngine,
│   │                       #   SandboxExecutionClient, LatencyModel, InflightCommand
│   ├── phixum-network/      # InfallibleMutex, EventBus, ArcSwap snapshots, SPSC channels,
│   │                       #   Priority_Queue, ExchangeAdapter trait, WebSocket transport
│   ├── phixum-deribit/      # Deribit adapter: HTTP client, WS data feed, WS execution
│   ├── phixum-strategy/     # Quote_Engine, OptionChainManager, VolSurfaceManager,
│   │                       #   DeltaHedger, CircuitBreaker, FillRateMonitor, Block_STM_Greeks
│   ├── phixum-persistence/  # PostgreSQL via sqlx, HotStuff_Commit, WAL replay
│   ├── phixum-grpc/         # tonic gRPC server, proto definitions
│   ├── phixum-ml/           # SpreadOptimiser, RegimeClassifier, ModelRegistry, ShadowMode
│   ├── phixum-research/     # BacktestEngine CLI, model training, PnL attribution
│   └── phixum-node/         # Binary entry point, config loading, system wiring
├── infra/
│   ├── terraform/          # AWS EKS, RDS, ECR, IAM, Secrets Manager modules
│   │   ├── modules/
│   │   ├── environments/   # staging.tfvars, production.tfvars
│   │   └── backend.tf      # S3 state + DynamoDB locking
│   ├── k8s/                # HPA, PDB, NetworkPolicy manifests
│   └── grafana/dashboards/ # JSON dashboard definitions
└── .github/workflows/
    ├── ci.yml              # build, test, clippy, fmt
    ├── deploy.yml          # ECR push + terraform apply
    └── ml-train.yml        # weekly model training pipeline
```

**Rationale**: Each crate maps to a team ownership boundary. This is the Tech Lead pattern from Keyrock's Technical Lead role requirement: "Guide system design, ensure scalability and resilience." The Diem codebase uses the same pattern — `diem-mempool`, `diem-consensus`, `diem-network` are all separate crates with clear ownership.

### Crate Dependency Graph

```
phixum-node
  ├── phixum-strategy
  │     ├── phixum-pricing
  │     ├── phixum-model
  │     ├── phixum-risk
  │     └── phixum-ml          # reads StrategyParams at runtime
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
        └── phixum-persistence  # reads fills for feature extraction

phixum-research (standalone binary)
  ├── phixum-ml
  ├── phixum-pricing
  └── phixum-model
```

No circular dependencies. `phixum-model` is the only crate with no internal dependencies — it is the shared vocabulary of the system.


### System Data Flow

```mermaid
graph TD
    A[Deribit WebSocket] -->|tokio-tungstenite| B[phixum-deribit: WS Receiver Task]
    B -->|crossbeam SPSC bounded 4096| C[phixum-strategy: Quote_Engine]
    C -->|rayon parallel| D[phixum-pricing: Block_STM_Greeks]
    D -->|PortfolioGreeks| E[phixum-risk: Risk_Gateway]
    E -->|validated order| F[phixum-execution: Order_Manager]
    F -->|JSON-RPC v2| G[Deribit WebSocket Execution]
    G -->|FillEvent| H[phixum-persistence: HotStuff_Commit]
    H -->|sqlx async| I[(PostgreSQL RDS)]
    D -->|PortfolioGreeks| J[phixum-grpc: tonic Server]
    J -->|gRPC streaming| K[External Consumers]
    I -->|fills + snapshots| L[phixum-ml: FeatureExtractor]
    L -->|StrategyParams| C
    M[S3: ModelRegistry] -->|model artefacts| L
    N[AWS Secrets Manager] -->|api_key, db_pass| B

    style B fill:#0f3460,stroke:#fff,color:#fff
    style C fill:#0f3460,stroke:#fff,color:#fff
    style D fill:#e94560,stroke:#fff,color:#fff
    style E fill:#e94560,stroke:#fff,color:#fff
    style L fill:#16213e,stroke:#fff,color:#fff
```

### Concurrency Model

The system is built around a **lock-free read, event-driven pub/sub** architecture. All frequently-read shared state is published via `ArcSwap<T>` atomic snapshots or broadcast channels. Locks (`InfallibleMutex`) are used only for write serialisation on low-frequency mutations (risk limit updates, config reloads). Readers on the hot path never acquire a lock.

The system runs the following Tokio tasks:
1. **WS Data Task** (`phixum-deribit`): Receives market data from Deribit, deserialises, publishes `TickEvent` to the EventBus. Pinned to CPU core 0.
2. **Quote Engine Task** (`phixum-strategy`): Subscribes to `TickEvent` via a dedicated crossbeam SPSC channel (capacity 4096). Reads `OptionChainSlice` and `PortfolioGreeks` via `ArcSwap::load()` (lock-free). Triggers Greeks recomputation via Rayon, generates quotes, submits to Risk_Gateway. Pinned to CPU core 1.
3. **WS Execution Task** (`phixum-deribit`): Sends orders to Deribit, receives fills, publishes `FillEvent` to the EventBus.
4. **Persistence Task** (`phixum-persistence`): Subscribes to `FillEvent` and `GreeksUpdate` events on the EventBus via a tokio mpsc channel, writes to PostgreSQL.
5. **gRPC Server Task** (`phixum-grpc`): Subscribes to `QuoteUpdate` and `GreeksUpdate` events on the EventBus. Reads shared state via `ArcSwap::load()` — no lock acquisition on the read path.
6. **Instrument Refresh Task** (`phixum-deribit`): Runs every 60 minutes, refreshes instrument list via HTTP.
7. **ML Params Refresh Task** (`phixum-ml`): Runs every `ml.refresh_interval_secs` (default 3600), loads latest `StrategyParams` from ModelRegistry or RegimeClassifier, publishes to Quote_Engine via `ArcSwap::store()`.
8. **Shadow Mode Task** (`phixum-ml`): Subscribes to `TickEvent` on the EventBus, simulates ML-parameter quotes, writes hypothetical PnL to `shadow_pnl` table.

**EventBus topology**:
```
Deribit WS Task  ──publish TickEvent──►  EventBus  ──SPSC──►  Quote Engine Task
                                                    ──broadcast──►  Shadow Mode Task
                                                    ──broadcast──►  Option Chain Manager

Order Manager    ──publish FillEvent──►  EventBus  ──broadcast──►  Persistence Task
                                                    ──broadcast──►  Option Chain Manager (triggers Greeks recompute)

Option Chain Mgr ──ArcSwap::store()──►  PortfolioGreeks snapshot  (read by Quote Engine, Risk Gateway, gRPC via ArcSwap::load())
                 ──publish GreeksUpdate──►  EventBus  ──broadcast──►  gRPC Server
                                                                   ──broadcast──►  Persistence Task

Quote Engine     ──ArcSwap::store()──►  QuoteUpdate snapshot  (read by gRPC via ArcSwap::load())
                 ──publish QuoteUpdate──►  EventBus  ──broadcast──►  gRPC Server
```


## Components and Interfaces

### phixum-model

Core domain types with no external dependencies beyond `serde`, `rust_decimal`, and `chrono`.

```rust
// Drawn directly from nautilus-model greeks.rs
pub struct OptionGreekValues { pub delta: f64, pub gamma: f64, pub vega: f64, pub theta: f64, pub rho: f64 }
impl Add for OptionGreekValues { ... }
impl Mul<f64> for OptionGreekValues { ... }

pub struct BlackScholesGreeksResult { pub price: f64, pub vol: f64, pub delta: f64,
    pub gamma: f64, pub vega: f64, pub theta: f64, pub itm_prob: f64 }

pub struct GreeksData { pub instrument_id: InstrumentId, pub is_call: bool,
    pub strike: f64, pub expiry_in_years: f64, pub quantity: f64,
    pub underlying_price: f64, pub vol: f64, pub greeks: OptionGreekValues, ... }

pub struct PortfolioGreeks { pub pnl: f64, pub greeks: OptionGreekValues, pub ts_event: u64 }
impl Add for PortfolioGreeks { ... }

// Drawn from nautilus-model option_chain.rs
pub enum StrikeRange { Fixed(Vec<f64>), AtmRelative { strikes_above: usize, strikes_below: usize }, AtmPercent { pct: f64 } }
pub struct OptionChainSlice { pub expiry: NaiveDate, pub atm_strike: Option<f64>,
    pub calls: BTreeMap<OrderedFloat<f64>, OptionStrikeData>,
    pub puts: BTreeMap<OrderedFloat<f64>, OptionStrikeData> }

// Drawn from nautilus-model crypto_option.rs
pub struct CryptoOption { pub id: InstrumentId, pub underlying: String,
    pub option_kind: OptionKind, pub strike_price: f64,
    pub expiration_ns: u64, pub price_precision: u8, ... }

pub struct FillEvent { pub ts_ns: u64, pub instrument_id: InstrumentId,
    pub side: Side, pub quantity: f64, pub price: f64, pub fee: f64,
    pub client_order_id: Uuid, pub exchange_order_id: String,
    pub greeks_snapshot: GreeksData }

pub struct OrderRequest { pub instrument_id: InstrumentId, pub side: Side,
    pub order_type: OrderType, pub quantity: f64, pub price: Option<f64>,
    pub priority: u32 }
```

### phixum-pricing

Pure functions, no I/O. The `BlackScholesReal` trait enables generic f32/f64 computation.

```rust
// Drawn from nautilus-model black_scholes.rs
pub trait BlackScholesReal: ... { fn splat(val: f64) -> Self; fn cdf(self) -> Self; ... }
impl BlackScholesReal for f32 { ... } // minimax polynomial approximations

pub fn compute_greeks<T: BlackScholesReal>(s: T, k: T, t: T, r: T, b: T, vol: T, is_call: T::Mask) -> Greeks<T>
pub fn compute_iv_and_greeks<T: BlackScholesReal>(mkt_price: T, s: T, k: T, t: T, r: T, b: T, is_call: T::Mask, initial_guess: T) -> Greeks<T>

// High-level API (drawn from nautilus-model greeks.rs)
pub fn black_scholes_greeks(s: f64, r: f64, b: f64, vol: f64, is_call: bool, k: f64, t: f64) -> BlackScholesGreeksResult
pub fn black_scholes_greeks_exact(s: f64, r: f64, b: f64, vol: f64, is_call: bool, k: f64, t: f64) -> BlackScholesGreeksResult
pub fn imply_vol(s: f64, r: f64, b: f64, is_call: bool, k: f64, t: f64, price: f64) -> f64
pub fn imply_vol_and_greeks(s: f64, r: f64, b: f64, is_call: bool, k: f64, t: f64, price: f64) -> BlackScholesGreeksResult
pub fn refine_vol_and_greeks(s: f64, r: f64, b: f64, is_call: bool, k: f64, t: f64, target_price: f64, initial_vol: f64) -> BlackScholesGreeksResult

// Vol surface interpolation (drawn from nautilus-model greeks.rs YieldCurveData)
pub struct VolSurface { tenors: Vec<f64>, strikes: Vec<f64>, vols: Vec<Vec<f64>> }
impl VolSurface { pub fn get_vol(&self, strike: f64, expiry_years: f64) -> f64 }
```


### phixum-network

Infrastructure primitives shared by all crates.

```rust
// Drawn from diem-infallible
pub struct InfallibleMutex<T>(Mutex<T>);
impl<T> InfallibleMutex<T> {
    pub fn lock(&self) -> MutexGuard<T> {
        self.0.lock().expect("infallible: lock cannot be poisoned in correct code")
    }
}
pub struct InfallibleRwLock<T>(RwLock<T>);

// EventBus — lock-free pub/sub backbone
// Writers publish new snapshots; readers load atomically with no lock
pub struct EventBus {
    tick_tx: crossbeam::channel::Sender<TickEvent>,       // SPSC to Quote Engine
    fill_tx: tokio::sync::broadcast::Sender<FillEvent>,   // fan-out to Persistence, Chain Manager
    greeks_tx: tokio::sync::broadcast::Sender<GreeksUpdate>, // fan-out to gRPC, Persistence
    quote_tx: tokio::sync::broadcast::Sender<QuoteUpdate>,   // fan-out to gRPC
}

// ArcSwap snapshots — lock-free reads on hot path
// Drawn from arc-swap crate; same pattern as NautilusTrader's shared state
pub type SharedChain = ArcSwap<HashMap<NaiveDate, OptionChainSlice>>;
pub type SharedGreeks = ArcSwap<PortfolioGreeks>;
pub type SharedParams = ArcSwap<StrategyParams>;

// ExchangeAdapter trait — enables multi-exchange support and sandbox mode (Req 12, 20)
#[async_trait]
pub trait ExchangeAdapter: Send + Sync {
    async fn connect(&mut self) -> Result<(), AdapterError>;
    async fn disconnect(&mut self) -> Result<(), AdapterError>;
    async fn subscribe_ticker(&mut self, instrument_id: &InstrumentId) -> Result<(), AdapterError>;
    async fn place_order(&mut self, order: OrderRequest) -> Result<String, AdapterError>;
    async fn cancel_order(&mut self, client_order_id: &str) -> Result<(), AdapterError>;
    async fn amend_order(&mut self, client_order_id: &str, new_price: f64, new_qty: f64) -> Result<(), AdapterError>;
    async fn get_instruments(&self, underlying: &str) -> Result<Vec<CryptoOption>, AdapterError>;
    async fn get_account_summary(&self) -> Result<AccountSummary, AdapterError>;
    async fn get_positions(&self) -> Result<Vec<Position>, AdapterError>;
    async fn get_open_orders(&self) -> Result<Vec<OpenOrder>, AdapterError>;
    async fn cancel_all_orders(&self) -> Result<(), AdapterError>;
}

// Priority_Queue — drawn from Diem shared-mempool PriorityIndex
pub struct PriorityQueue<T: Ord> { heap: BinaryHeap<PrioritisedItem<T>> }
impl<T: Ord> PriorityQueue<T> {
    pub fn push(&mut self, item: T, priority: u32) { ... }
    pub fn pop(&mut self) -> Option<T> { ... }
}
```

### phixum-deribit

Implements `ExchangeAdapter` for Deribit. Drawn from `nautilus-deribit` adapter.

```rust
// Drawn from nautilus-deribit config.rs
pub struct DeribitConfig {
    pub api_key: Option<String>, pub api_secret: Option<String>,
    pub environment: DeribitEnvironment,  // Mainnet | Testnet
    pub ws_url: String, pub http_base_url: String,
    pub heartbeat_interval_secs: u64,     // default 30
    pub update_instruments_interval_mins: u64,  // default 60
    pub max_retries: u32, pub retry_delay_initial_ms: u64, pub retry_delay_max_ms: u64,
}

pub struct DeribitAdapter { config: DeribitConfig, ws_conn: Option<WsConnection>, ... }
impl ExchangeAdapter for DeribitAdapter { ... }

// Drawn from nautilus-deribit data_types.rs
pub struct DvolvUpdate { pub index_name: String, pub volatility: f64, pub ts_event: u64 }
```

The Deribit adapter uses JSON-RPC v2 over WebSocket (`wss://www.deribit.com/ws/api/v2`). Authentication uses `public/auth` with `client_credentials` grant type. Subscriptions use `public/subscribe` with channel names like `ticker.BTC-28MAR25-50000-C.100ms`.


### phixum-risk

```rust
// Drawn from diem job-readme move_risk_gateway.rs — resource-oriented collateral
// Collateral_Resource is non-copyable (no Clone, no Copy) — Move-VM pattern
pub struct CollateralResource {
    pub amount_usd: f64,
    _private: (),  // prevents struct literal construction outside this module
}
impl CollateralResource {
    pub fn new(amount_usd: f64) -> Self { ... }
    pub fn consume(self) -> f64 { self.amount_usd }  // moves out, cannot be used again
}

pub struct RiskLimits {
    pub max_net_delta_btc: f64, pub max_net_delta_eth: f64,
    pub max_net_vega_btc: f64, pub max_net_vega_eth: f64,
    pub max_notional_per_order: f64, pub max_open_orders_per_instrument: usize,
}

pub enum RiskRejection { DeltaLimitBreached { current: f64, limit: f64 },
    VegaLimitBreached { current: f64, limit: f64 },
    NotionalLimitBreached { notional: f64, limit: f64 },
    InsufficientCollateral { available: f64, required: f64 },
    TooManyOpenOrders { count: usize, limit: usize } }

pub struct RiskGateway {
    limits: RiskLimits,
    portfolio_greeks: InfallibleRwLock<PortfolioGreeks>,
    available_collateral: InfallibleMutex<f64>,
}
impl RiskGateway {
    pub fn validate_order(&self, order: &OrderRequest, collateral: CollateralResource)
        -> Result<CollateralResource, RiskRejection> { ... }
}
```

### phixum-execution

```rust
// In-memory matching core — drawn from NautilusTrader OrderMatchingCore
// BTreeMap + SmallVec for zero-alloc price-time priority matching
pub struct InMemoryMatchingCore {
    bid_limits: BTreeMap<Price, SmallVec<[RestingOrder; 4]>>,
    ask_limits: BTreeMap<Price, SmallVec<[RestingOrder; 4]>>,
    bid_stops:  BTreeMap<Price, SmallVec<[RestingOrder; 4]>>,
    ask_stops:  BTreeMap<Price, SmallVec<[RestingOrder; 4]>>,
    order_index: AHashMap<ClientOrderId, (Side, BookKind, Price)>,
    bid: Option<Price>, ask: Option<Price>, last: Option<Price>,
}
impl InMemoryMatchingCore {
    pub fn add_order(&mut self, order: RestingOrder) { ... }
    pub fn delete_order(&mut self, id: ClientOrderId) -> Result<(), OrderError> { ... }
    pub fn iterate_bids(&self) -> Vec<MatchAction> { ... }
    pub fn iterate_asks(&self) -> Vec<MatchAction> { ... }
}

// Latency model — drawn from NautilusTrader StaticLatencyModel
pub trait LatencyModel: Debug {
    fn get_insert_latency(&self) -> UnixNanos;
    fn get_update_latency(&self) -> UnixNanos;
    fn get_delete_latency(&self) -> UnixNanos;
}
pub struct StaticLatencyModel {
    base_latency_nanos: UnixNanos,
    insert_latency_nanos: UnixNanos,  // base + insert
    update_latency_nanos: UnixNanos,  // base + update
    delete_latency_nanos: UnixNanos,  // base + delete
}

// Inflight command queue — drawn from NautilusTrader SimulatedExchange
#[derive(Eq, PartialEq)]
struct InflightCommand { timestamp: UnixNanos, counter: u32, command: TradingCommand }
impl Ord for InflightCommand { /* reverse: earliest timestamp = highest priority */ }

// In-memory matching engine
pub struct InMemoryMatchingEngine {
    core: InMemoryMatchingCore,
    latency_model: Option<Box<dyn LatencyModel>>,
    inflight_queue: BinaryHeap<InflightCommand>,
    event_tx: tokio::sync::mpsc::Sender<OrderEventAny>,  // async channel, no RefCell re-entrancy
}
impl InMemoryMatchingEngine {
    pub fn process_quote_tick(&mut self, quote: &QuoteTick) { ... }
    pub fn process_trade_tick(&mut self, trade: &TradeTick) { ... }
    pub fn process_order_book_delta(&mut self, delta: &OrderBookDelta) { ... }
    pub fn send_command(&mut self, cmd: TradingCommand, ts_now: UnixNanos) { ... }
    pub fn advance_clock(&mut self, ts_now: UnixNanos) { /* drain inflight_queue */ }
}

// Sandbox execution client — implements ExchangeAdapter for paper trading
// Drawn from NautilusTrader SandboxExecutionClient
pub struct SandboxExecutionClient {
    engines: AHashMap<InstrumentId, InMemoryMatchingEngine>,
    event_bus: Arc<EventBus>,
    // Subscribes to TickEvent on EventBus via typed handlers (Weak refs, no ownership cycles)
}
impl ExchangeAdapter for SandboxExecutionClient { ... }

// Live order manager
pub struct OrderManager {
    open_orders: InfallibleMutex<HashMap<Uuid, OpenOrder>>,
    positions: InfallibleMutex<HashMap<InstrumentId, Position>>,
    adapter: Arc<dyn ExchangeAdapter>,
    event_bus: Arc<EventBus>,
}
impl OrderManager {
    pub async fn submit_order(&self, order: OrderRequest, collateral: CollateralResource)
        -> Result<Uuid, ExecutionError> { ... }
    pub async fn cancel_order(&self, client_order_id: Uuid) -> Result<(), ExecutionError> { ... }
    pub async fn amend_order(&self, client_order_id: Uuid, new_price: f64, new_qty: f64)
        -> Result<(), ExecutionError> { ... }
    pub fn handle_fill(&self, fill: FillEvent) {
        // update position, release CollateralResource, publish FillEvent to EventBus
    }
}
```

### phixum-strategy

```rust
pub struct QuoteEngine {
    pricing: Arc<PricingEngine>,
    risk: Arc<RiskGateway>,
    execution: Arc<OrderManager>,
    chain_manager: Arc<OptionChainManager>,
    shared_chain: Arc<SharedChain>,      // ArcSwap — lock-free read
    shared_greeks: Arc<SharedGreeks>,    // ArcSwap — lock-free read
    shared_params: Arc<SharedParams>,    // ArcSwap — lock-free read
    config: QuoteConfig,
    tick_rx: crossbeam::channel::Receiver<TickEvent>,  // SPSC from EventBus, capacity 4096
}

pub struct QuoteConfig {
    pub strike_range: StrikeRange,
    pub half_spread_vv: f64,
    pub max_delta_skew: f64,
    pub delta_skew_factor: f64,
    pub stale_quote_timeout_ms: u64,
}

// Option chain manager — publishes via ArcSwap, no lock on read path
pub struct OptionChainManager {
    shared_chain: Arc<SharedChain>,   // writers call store(), readers call load()
    shared_greeks: Arc<SharedGreeks>,
    event_bus: Arc<EventBus>,
}
impl OptionChainManager {
    pub fn on_tick(&self, tick: TickEvent) {
        // 1. Update OptionChainSlice in local buffer
        // 2. ArcSwap::store(Arc::new(updated_chain))  — atomic, no lock
        // 3. Trigger parallel Greeks recompute
        // 4. ArcSwap::store(Arc::new(new_greeks))
        // 5. event_bus.publish(GreeksUpdate)
    }
}

// Block_STM_Greeks — drawn from Diem block_stm_matching.rs parallel execution pattern
pub fn compute_portfolio_greeks_parallel(
    positions: &[(InstrumentId, f64, f64)],  // (id, quantity, current_iv)
    spot: f64, rate: f64,
) -> PortfolioGreeks {
    positions.par_iter()
        .map(|(id, qty, iv)| compute_position_greeks(id, *qty, *iv, spot, rate))
        .reduce(PortfolioGreeks::default, |a, b| a + b)
}
```


### phixum-persistence

```rust
// HotStuff_Commit — drawn from diem hotstuff_consensus.rs three-phase pattern
// Phase 1: Write to pending_fills (staging)
// Phase 2: Confirm write (quorum in distributed case; local fsync in single-node)
// Phase 3: Move to fills (commit)
pub struct PersistenceLayer { pool: PgPool }
impl PersistenceLayer {
    pub async fn commit_fill(&self, fill: &FillEvent) -> Result<(), PersistenceError> {
        // Phase 1: INSERT INTO pending_fills ...
        // Phase 2: SELECT to confirm row exists
        // Phase 3: INSERT INTO fills ... DELETE FROM pending_fills ...
        // All in a single transaction for atomicity
    }
    pub async fn commit_portfolio_snapshot(&self, greeks: &PortfolioGreeks) -> Result<(), PersistenceError> { ... }
}
```

**PostgreSQL Schema**:
```sql
CREATE TABLE fills (
    id BIGSERIAL PRIMARY KEY,
    ts_ns BIGINT NOT NULL,
    instrument_id TEXT NOT NULL,
    side TEXT NOT NULL,
    quantity DOUBLE PRECISION NOT NULL,
    price DOUBLE PRECISION NOT NULL,
    fee DOUBLE PRECISION NOT NULL,
    client_order_id UUID NOT NULL,
    exchange_order_id TEXT NOT NULL,
    delta DOUBLE PRECISION, gamma DOUBLE PRECISION,
    vega DOUBLE PRECISION, theta DOUBLE PRECISION,
    underlying_price DOUBLE PRECISION, vol DOUBLE PRECISION
);
CREATE TABLE pending_fills (LIKE fills INCLUDING ALL);
CREATE TABLE portfolio_greeks_snapshots (
    id BIGSERIAL PRIMARY KEY, ts_ns BIGINT NOT NULL,
    net_delta DOUBLE PRECISION, net_gamma DOUBLE PRECISION,
    net_vega DOUBLE PRECISION, net_theta DOUBLE PRECISION, pnl DOUBLE PRECISION
);
```

### phixum-grpc

Proto definition (`phixum-grpc/proto/phixum.proto`):
```protobuf
service phixumService {
  rpc GetPortfolioGreeks(PortfolioGreeksRequest) returns (PortfolioGreeksResponse);
  rpc GetPositions(PositionsRequest) returns (PositionsResponse);
  rpc GetOptionChain(OptionChainRequest) returns (OptionChainResponse);
  rpc StreamQuotes(StreamQuotesRequest) returns (stream QuoteUpdate);
  rpc StreamPortfolioGreeks(StreamGreeksRequest) returns (stream PortfolioGreeksResponse);
}
```

### phixum-node

Entry point. Loads TOML config, wires all components, starts Tokio runtime.

```rust
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = phixumConfig::load("config/default.toml")?;
    // Wire: adapter → channels → strategy → risk → execution → persistence → grpc
    // Start all tasks, await shutdown signal (SIGTERM/SIGINT)
}
```


## Data Models

### Key Type Relationships

```
CryptoOption (phixum-model)
  └── identified by InstrumentId (e.g. "BTC-28MAR25-50000-C.DERIBIT")
  └── has strike_price: f64, expiration_ns: u64, option_kind: OptionKind

OptionChainSlice (phixum-model)
  └── keyed by expiry: NaiveDate
  └── calls: BTreeMap<OrderedFloat<f64>, OptionStrikeData>
  └── puts:  BTreeMap<OrderedFloat<f64>, OptionStrikeData>
  └── OptionStrikeData { quote: QuoteTick, greeks: Option<OptionGreeks> }

GreeksData (phixum-model)
  └── instrument_id, is_call, strike, expiry_in_years
  └── quantity, underlying_price, vol
  └── greeks: OptionGreekValues { delta, gamma, vega, theta, rho }
  └── itm_prob: f64

PortfolioGreeks (phixum-model)
  └── greeks: OptionGreekValues (net across all positions)
  └── pnl: f64, ts_event: u64
  └── impl Add: enables parallel reduction

CollateralResource (phixum-risk)
  └── amount_usd: f64
  └── NOT Clone, NOT Copy — Move-VM pattern
  └── consumed by OrderManager on fill/cancel
```

### Configuration Model

```toml
# config/default.toml
[deribit]
environment = "testnet"          # "mainnet" | "testnet"
api_key = ""                     # override with phixum_DERIBIT_API_KEY
api_secret = ""                  # override with phixum_DERIBIT_API_SECRET
heartbeat_interval_secs = 30
update_instruments_interval_mins = 60
max_retries = 3

[strategy]
underlyings = ["BTC", "ETH"]
strike_range = { type = "AtmRelative", strikes_above = 5, strikes_below = 5 }
half_spread_vv = 0.005
max_delta_skew = 0.1
delta_skew_factor = 0.001
stale_quote_timeout_ms = 5000

[execution]
execution_mode = "live"          # "live" | "sandbox"
sandbox_base_latency_ns = 500000 # 500µs simulated base latency in sandbox mode
sandbox_insert_latency_ns = 200000
sandbox_update_latency_ns = 150000
sandbox_delete_latency_ns = 100000

[risk]
max_net_delta_btc = 1.0
max_net_delta_eth = 2.0
max_net_vega_btc = 100.0
max_net_vega_eth = 200.0
max_notional_per_order = 100000.0
max_open_orders_per_instrument = 2
initial_collateral_usd = 50000.0

[persistence]
database_url = "postgres://phixum:phixum@localhost:5432/phixum"
max_pool_size = 10

[grpc]
listen_addr = "0.0.0.0:50051"
allowed_tokens = ["dev-token-1"]

[observability]
metrics_port = 9090
latency_alert_threshold_us = 5000
cpu_pinning = false
```


## Design Decisions

### 1. f32 for Greeks Hot-Path, f64 for Risk Aggregation

**Decision**: Use `compute_greeks::<f32>` for the quoting hot-path; use `black_scholes_greeks_exact` (f64) for risk aggregation and reconciliation.

**Rationale**: The NautilusTrader benchmark shows f32 Black-Scholes is 4x faster than f64 with a price error of less than 1e-4 — acceptable for quoting where the bid/ask spread is typically 50-100x larger than the pricing error. For risk aggregation, where small errors compound across hundreds of positions, f64 precision is required. This is the same approach used in `nautilus-model/src/data/greeks.rs`: `black_scholes_greeks` uses `compute_greeks::<f32>` internally and casts to f64 on output.

### 2. Halley Iteration for IV Refinement

**Decision**: Use a single Halley step (`compute_iv_and_greeks::<f32>`) for the quoting hot-path IV refinement, seeded with the previous tick's IV as the initial guess.

**Rationale**: The `nautilus-model/src/data/black_scholes.rs` implementation proves that a single Halley step achieves less than 1% relative error when the initial guess is within 25% of the true volatility. Since consecutive ticks rarely move IV by more than 5%, the previous tick's IV is always a good initial guess. This avoids the overhead of the full convergence solver (`imply_vol`) on every tick. The full solver is used only on startup and after large IV jumps.

### 3. Crossbeam SPSC over std::sync::mpsc

**Decision**: Use `crossbeam::channel::bounded(4096)` for the network-to-engine data path.

**Rationale**: Crossbeam's bounded channel is zero-allocation on the hot path (no heap allocation per message), cache-line aligned, and provides bounded backpressure. This is the same reason Diem uses crossbeam in `shared-mempool`: the `diem-keyrock-hft/src/examples/crossbeam_lockfree_book.rs` example demonstrates the SPSC pattern. `std::sync::mpsc` allocates per message and has higher latency under contention.

### 4. Rayon for Parallel Greeks (Block-STM Pattern)

**Decision**: Use Rayon's `par_iter()` for parallel portfolio Greeks computation.

**Rationale**: Drawn from Diem's Block-STM parallel executor. Each position's Greeks computation is independent (no shared mutable state), making it embarrassingly parallel. Rayon's work-stealing scheduler automatically balances load across available cores. The `compute_portfolio_greeks_parallel` function partitions positions across threads and reduces via `PortfolioGreeks::add` — a confluence property (order of reduction doesn't affect the result).

### 5. sqlx over Diesel

**Decision**: Use `sqlx` for PostgreSQL access.

**Rationale**: sqlx is async-native (works directly with Tokio), provides compile-time query checking via the `sqlx::query!` macro, and has no ORM overhead. Diesel requires a synchronous connection pool and a blocking thread pool for async use. The Keyrock job description explicitly lists "PostgreSQL preferred" — sqlx is the idiomatic async Rust choice for PostgreSQL.

### 6. tonic gRPC over REST

**Decision**: Use `tonic` for the external API.

**Rationale**: Binary protocol (protobuf) is more efficient than JSON for high-frequency data. Server-streaming RPCs (`StreamQuotes`, `StreamPortfolioGreeks`) are a natural fit for push-based market data. Type-safe codegen from `.proto` files eliminates serialisation bugs. The Keyrock job description states "Strong knowledge of gRPC" as a preferred requirement.

### 7. Infallible Mutex Wrappers

**Decision**: All `Mutex` and `RwLock` instances protecting trading state use `InfallibleMutex`/`InfallibleRwLock` wrappers.

**Rationale**: Drawn directly from `diem-infallible`. In trading, a poisoned lock means stale prices or double execution — financial loss. The `diem-infallible` philosophy is: if a lock is poisoned, the thread that poisoned it already panicked, which means the system is in an undefined state. The correct response is to crash fast and restart clean, not to propagate the poisoned state. The `expect("infallible: lock cannot be poisoned in correct code")` message makes the invariant explicit in the code.

### 8. CollateralResource as Non-Copyable Type (Move-VM Pattern)

**Decision**: `CollateralResource` does not implement `Clone` or `Copy`. It can only be moved.

**Rationale**: Drawn from the Move-VM resource semantics demonstrated in `diem-keyrock-hft/src/examples/move_risk_gateway.rs`. By making collateral a non-copyable type, the Rust type system enforces that collateral cannot be double-spent: once moved into an order record, it cannot be used for another order until explicitly released (on fill or cancel). This eliminates an entire class of financial bugs at compile time.

### 9. HotStuff Three-Phase Commit for Fill Persistence

**Decision**: Fill records go through a three-phase commit: write to `pending_fills`, confirm, move to `fills`.

**Rationale**: Drawn from `diem-keyrock-hft/src/examples/hotstuff_consensus.rs`. In a single-node deployment, this is implemented as a database transaction with an intermediate staging table. If the process crashes between phase 1 and phase 3, the `pending_fills` table acts as a write-ahead log — on restart, the system can recover uncommitted fills. This ensures zero data loss on fills, which is a hard requirement for any production trading system.

### 10. ArcSwap for Lock-Free Shared State Reads

**Decision**: All frequently-read shared state (`OptionChainSlice`, `PortfolioGreeks`, `StrategyParams`) is published via `ArcSwap<T>` rather than `Arc<RwLock<T>>`.

**Rationale**: `ArcSwap::load()` is a single atomic pointer load — no lock acquisition, no contention, no priority inversion. Writers call `ArcSwap::store(Arc::new(new_snapshot))` after computing a new value. This is the same pattern used in NautilusTrader's shared state management. On the quote hot-path, the Quote_Engine calls `shared_chain.load()` and `shared_greeks.load()` on every tick — these must never block. `RwLock` read-locks can still block under write contention; `ArcSwap` cannot.

### 11. EventBus for Decoupled Pub/Sub

**Decision**: All cross-component communication uses the EventBus (crossbeam SPSC for the hot path, `tokio::sync::broadcast` for fan-out) rather than direct function calls or shared mutexes.

**Rationale**: Drawn from NautilusTrader's `msgbus` pattern (`subscribe_quotes`, `subscribe_trades`, typed handlers with `WeakCell` references). Decoupling producers from consumers means: (1) the Deribit adapter doesn't need to know about the Quote_Engine; (2) adding a new consumer (e.g., Shadow Mode) requires only a new subscription, not a code change in the producer; (3) the hot path (SPSC channel) is zero-allocation and zero-lock.

### 12. SandboxExecutionClient for Unified Live/Paper/Backtest

**Decision**: `SandboxExecutionClient` implements the same `ExchangeAdapter` trait as `DeribitAdapter`. The execution mode is selected at startup via `execution_mode` config.

**Rationale**: Drawn from NautilusTrader's `SandboxExecutionClient` pattern. The Quote_Engine, Risk_Gateway, and Order_Manager are completely unaware of whether they are running against a live exchange or an in-memory simulation. This enables: (1) paper trading with zero code changes; (2) backtesting through the full strategy stack; (3) CI integration tests that don't require a live exchange connection. The `InMemoryMatchingEngine` uses a `BinaryHeap<InflightCommand>` to simulate configurable latency, making backtest fill timing realistic.


## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system — essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Black-Scholes Put-Call Parity

*For any* valid option inputs (s > 0, k > 0, t > 0, vol > 0, r ≥ 0, b ≥ 0), the difference between the call price and put price computed by the Pricing_Engine SHALL equal the theoretical put-call parity value: `call_price - put_price ≈ s * exp((b-r)*t) - k * exp(-r*t)`, within a tolerance of 1e-3.

**Validates: Requirements 1.1, 1.2**

### Property 2: f32/f64 Pricing Consistency

*For any* valid option inputs, the price computed by the f32 hot-path (`black_scholes_greeks`) SHALL agree with the exact f64 implementation (`black_scholes_greeks_exact`) within a tolerance of 1e-4 for price and 1e-3 for each Greek.

**Validates: Requirements 1.2, 1.3**

### Property 3: Greeks Algebraic Laws

*For any* two `OptionGreekValues` instances `a` and `b`, and any scalar `s: f64`:
- Addition is commutative: `a + b == b + a`
- Scalar multiplication distributes: `2.0 * a == a + a`
- Zero is the additive identity: `a + OptionGreekValues::default() == a`

**Validates: Requirements 1.7, 5.2**

### Property 4: Implied Volatility Round-Trip

*For any* valid option inputs and any implied volatility `vol_true` in [0.01, 5.0], computing the theoretical price from `vol_true` and then recovering the implied volatility via `imply_vol` SHALL return a value within 1e-4 of `vol_true`.

**Validates: Requirements 2.1, 2.2**

### Property 5: Halley Solver Convergence from Near-Guess

*For any* valid option inputs and any initial guess `vol_guess` where `|vol_guess - vol_true| / vol_true < 0.25`, a single Halley step via `compute_iv_and_greeks::<f32>` SHALL return a volatility within 1% relative error of `vol_true`.

**Validates: Requirements 2.3, 2.6**

### Property 6: IV Solver Output Always in Valid Range

*For any* inputs (including adversarial: deep OTM, near-zero expiry, extreme prices), the IV solver SHALL return a value in [1e-6, 10.0] and SHALL NOT panic.

**Validates: Requirements 2.4, 2.5**

### Property 7: Quote Spread Symmetry

*For any* mid implied volatility `mid_iv > 0` and half-spread `half_spread > 0`, the Quote_Engine's bid/ask generation SHALL satisfy: `bid_iv + ask_iv == 2 * mid_iv` and `ask_iv - bid_iv == 2 * half_spread`.

**Validates: Requirements 3.2, 3.3**

### Property 8: Bid Price Strictly Less Than Ask Price

*For any* valid (mid_iv, half_spread > 0, s, k, t, r, b), the bid price computed from `bid_iv = mid_iv - half_spread` SHALL be strictly less than the ask price computed from `ask_iv = mid_iv + half_spread`.

**Validates: Requirements 3.2, 3.3**

### Property 9: OptionChainSlice Update Idempotence

*For any* sequence of N ticker updates to the same strike in an `OptionChainSlice`, the slice SHALL reflect only the most recent update — applying the same update twice SHALL produce the same result as applying it once.

**Validates: Requirements 4.4, 4.5**

### Property 10: Portfolio Greeks Aggregation Correctness

*For any* set of positions `{(instrument_i, quantity_i, greeks_i)}`, the `PortfolioGreeks` computed by the aggregation function SHALL equal the manual sum `Σ quantity_i * greeks_i` for each Greek component (delta, gamma, vega, theta), within floating-point tolerance of 1e-9.

**Validates: Requirements 5.2, 5.3**

### Property 11: Parallel Greeks Equals Serial Greeks (Confluence)

*For any* set of positions, the `PortfolioGreeks` computed by `compute_portfolio_greeks_parallel` (Rayon) SHALL equal the result of computing the same positions serially, within floating-point tolerance of 1e-9. The order of parallel reduction SHALL NOT affect the result.

**Validates: Requirements 5.3, 5.4**

### Property 12: Risk Gateway Rejects All Limit-Breaching Orders

*For any* combination of (current_portfolio_greeks, order, risk_limits), if the order would cause any limit to be breached (delta, vega, notional, open orders), the Risk_Gateway SHALL return `Err(RiskRejection)`. If the order is within all limits, the Risk_Gateway SHALL return `Ok`.

**Validates: Requirements 6.1, 6.2**

### Property 13: Collateral Check Correctness

*For any* (available_collateral, required_margin), the Risk_Gateway SHALL reject the order if and only if `available_collateral < required_margin`.

**Validates: Requirements 6.3**

### Property 14: Client Order ID Uniqueness

*For any* N order submissions (N ≥ 2), all assigned client order IDs SHALL be distinct (no two orders share the same UUID).

**Validates: Requirements 7.1**

### Property 15: Fill Updates Position Correctly

*For any* (initial_position_quantity, fill_quantity, fill_side), after processing the fill, the new position quantity SHALL equal `initial_quantity + fill_quantity` (for buys) or `initial_quantity - fill_quantity` (for sells).

**Validates: Requirements 7.3, 5.1**

### Property 16: Priority Queue Ordering Invariant

*For any* set of orders with assigned priorities, dequeuing all orders from the Priority_Queue SHALL yield them in non-increasing priority order (highest priority first).

**Validates: Requirements 11.2**

### Property 17: SPSC Channel Lossless Delivery

*For any* N messages sent through the crossbeam SPSC channel, exactly N messages SHALL be received, in the same order they were sent.

**Validates: Requirements 11.1, 3.7**

### Property 18: Configuration Validation Completeness

*For any* configuration with K invalid fields, the validation function SHALL return an error that mentions all K invalid fields (not just the first one encountered).

**Validates: Requirements 13.2**

### Property 19: InMemoryMatchingCore Price-Time Priority

*For any* set of resting limit orders at the same price level, `iterate_bids` and `iterate_asks` SHALL yield `MatchAction::FillLimit` events in FIFO insertion order (time priority within a price level).

**Validates: Requirement 20.2**

### Property 20: InMemoryMatchingCore No Duplicate Fills

*For any* sequence of `add_order` / `delete_order` / `iterate` calls, no `ClientOrderId` SHALL appear in more than one `MatchAction` per iteration cycle.

**Validates: Requirement 20.2**

### Property 21: InflightCommand Queue Ordering

*For any* set of N commands with timestamps `t_1 ≤ t_2 ≤ ... ≤ t_N`, draining the `BinaryHeap<InflightCommand>` SHALL yield commands in non-decreasing timestamp order (earliest first).

**Validates: Requirement 20.5**

### Property 22: ArcSwap Snapshot Consistency

*For any* sequence of `ArcSwap::store(v_i)` calls followed by `ArcSwap::load()`, the loaded value SHALL be the most recently stored value `v_i` — no stale reads, no torn reads.

**Validates: Requirements 3.8, 5.5**

### Property 23: SandboxExecutionClient Fill Correctness

*For any* limit order at price P and a quote tick with bid ≤ P ≤ ask (for a buy), the `SandboxExecutionClient` SHALL generate exactly one `FillEvent` with quantity equal to the order quantity and price equal to P.

**Validates: Requirement 20.6, 20.7**


## Error Handling

### Error Taxonomy

Each crate defines its own error type using `thiserror`:

```rust
// phixum-pricing
#[derive(Debug, thiserror::Error)]
pub enum PricingError {
    #[error("invalid input: {0}")] InvalidInput(String),
    #[error("iv solver failed to converge")] IvConvergenceFailed,
}

// phixum-risk
#[derive(Debug, thiserror::Error)]
pub enum RiskError {
    #[error("risk rejection: {0:?}")] Rejected(RiskRejection),
    #[error("lock error: {0}")] LockError(String),
}

// phixum-execution
#[derive(Debug, thiserror::Error)]
pub enum ExecutionError {
    #[error("adapter error: {0}")] AdapterError(#[from] AdapterError),
    #[error("order not found: {0}")] OrderNotFound(Uuid),
    #[error("risk rejected: {0:?}")] RiskRejected(RiskRejection),
}

// phixum-persistence
#[derive(Debug, thiserror::Error)]
pub enum PersistenceError {
    #[error("database error: {0}")] Database(#[from] sqlx::Error),
    #[error("max retries exceeded")] MaxRetriesExceeded,
}
```

### Error Propagation Policy

- **Pricing errors**: Return `Result`, never panic. Invalid inputs return `Err(PricingError::InvalidInput)`.
- **Risk rejections**: Return `Err(RiskError::Rejected)` — not a panic, not a log-and-continue. The caller (Quote_Engine) decides whether to retry with a smaller order.
- **Adapter errors**: Transient errors (network timeout, rate limit) trigger retry with backoff. Permanent errors (invalid credentials, instrument not found) propagate up to the node and trigger a graceful shutdown.
- **Persistence errors**: Retry up to 3 times. On max retries, log CRITICAL and write to local WAL file. Never block the trading path.
- **Lock errors**: `InfallibleMutex` panics on poisoned lock — this is intentional. A poisoned lock means a thread panicked while holding it, leaving shared state undefined. The correct response is to crash and restart.

### Graceful Shutdown

On SIGTERM or SIGINT:
1. Stop accepting new market data ticks (close SPSC channel sender).
2. Cancel all open quotes on Deribit.
3. Wait for in-flight fills to be persisted (drain persistence channel).
4. Close database connection pool.
5. Exit with code 0.


## Testing Strategy

### Dual Testing Approach

phixum uses both unit/property tests and integration tests. They are complementary:
- **Property tests** verify universal correctness properties across all inputs (pricing math, aggregation, risk logic, channel behaviour).
- **Unit tests** verify specific examples, edge cases, and error conditions.
- **Integration tests** verify infrastructure wiring (Deribit connectivity, PostgreSQL writes, gRPC responses).

### Property-Based Testing

phixum uses the `proptest` crate for property-based testing. Each property test runs a minimum of 1000 iterations.

**Property test configuration** (in each crate's `proptest.toml`):
```toml
[proptest]
cases = 1000
max_shrink_iters = 1000
```

**Tag format**: Each property test is annotated with a comment:
```rust
// Feature: phixum, Property N: <property_text>
proptest! {
    #[test]
    fn test_put_call_parity(s in 1.0f64..200.0, k in 1.0f64..200.0, ...) {
        // ...
    }
}
```

**Property test locations**:
- `phixum-pricing/src/tests/property_tests.rs`: Properties 1–6 (pricing, IV)
- `phixum-strategy/src/tests/property_tests.rs`: Properties 7–11 (quoting, Greeks aggregation)
- `phixum-risk/src/tests/property_tests.rs`: Properties 12–13 (risk gateway)
- `phixum-execution/src/tests/property_tests.rs`: Properties 14–15, 19–23 (order management, in-memory engine, ArcSwap)
- `phixum-network/src/tests/property_tests.rs`: Properties 16–17 (channel, priority queue)
- `phixum-node/src/tests/property_tests.rs`: Property 18 (configuration)

### Unit Tests

Each crate has unit tests covering:
- Specific examples with known correct outputs (e.g., ATM option with textbook values)
- Edge cases: zero expiry, deep ITM/OTM, zero vol, maximum vol
- Error conditions: invalid inputs, network failures (mocked), database failures (mocked)

### Integration Tests

Located in `phixum-node/tests/integration/`:
- `test_deribit_connectivity.rs`: Connect to Deribit testnet, load instruments, subscribe to one ticker
- `test_full_quote_cycle.rs`: End-to-end: receive tick → compute Greeks → generate quote → submit order (testnet)
- `test_persistence.rs`: Write fill to PostgreSQL, query back, verify all fields
- `test_grpc_api.rs`: Start gRPC server, connect client, call all RPC methods

### Benchmarks

Located in `phixum-pricing/benches/` and `phixum-strategy/benches/`:
- `bench_black_scholes_f32.rs`: Throughput of `compute_greeks::<f32>` (target: >1M calls/sec)
- `bench_black_scholes_f64.rs`: Throughput of `black_scholes_greeks_exact` (target: >250K calls/sec)
- `bench_portfolio_greeks_parallel.rs`: Latency for 500 positions (target: <10ms P99)
- `bench_iv_solver.rs`: Throughput of `imply_vol_and_greeks` (target: >100K calls/sec)

### CI Pipeline

```yaml
# .github/workflows/ci.yml
jobs:
  check:
    steps:
      - cargo fmt --check
      - cargo clippy -- -D warnings
      - cargo test --workspace
      - cargo build --release
      - cargo tarpaulin --workspace --min-coverage 80
```
