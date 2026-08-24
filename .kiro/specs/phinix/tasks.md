# Tasks

## Task 1: Workspace Scaffold and phixum-model Crate

Set up the Cargo workspace and implement all domain types in `phixum-model`.

- [ ] 1.1 Create the Cargo workspace root (`Cargo.toml`) with all 12 crate members: `phixum-model`, `phixum-pricing`, `phixum-risk`, `phixum-execution`, `phixum-network`, `phixum-deribit`, `phixum-strategy`, `phixum-persistence`, `phixum-grpc`, `phixum-ml`, `phixum-research`, `phixum-node`
- [~] 1.2 Implement `OptionGreekValues` struct with `delta`, `gamma`, `vega`, `theta`, `rho` fields; implement `Add`, `Mul<f64>`, `Default`, `Debug`, `Clone`, `Copy`, `PartialEq`, `Serialize`, `Deserialize`
- [~] 1.3 Implement `BlackScholesGreeksResult` struct with `price`, `vol`, `delta`, `gamma`, `vega`, `theta`, `itm_prob` fields and `HasGreeks` trait
- [~] 1.4 Implement `GreeksData` struct with `instrument_id`, `is_call`, `strike`, `expiry_in_years`, `quantity`, `underlying_price`, `vol`, `greeks: OptionGreekValues`, `itm_prob` fields and `HasGreeks` trait
- [~] 1.5 Implement `PortfolioGreeks` struct with `greeks: OptionGreekValues`, `pnl`, `ts_event` fields; implement `Add`, `Default`; implement `HasGreeks` trait
- [~] 1.6 Implement `CryptoOption` struct with `id: InstrumentId`, `underlying`, `option_kind: OptionKind`, `strike_price`, `expiration_ns`, `price_precision` fields
- [~] 1.7 Implement `OptionChainSlice` struct with `expiry: NaiveDate`, `atm_strike: Option<f64>`, `calls: BTreeMap<OrderedFloat<f64>, OptionStrikeData>`, `puts: BTreeMap<OrderedFloat<f64>, OptionStrikeData>`; implement `update_strike` method
- [~] 1.8 Implement `StrikeRange` enum with `Fixed(Vec<f64>)`, `AtmRelative { strikes_above, strikes_below }`, `AtmPercent { pct }` variants
- [~] 1.9 Implement `FillEvent` struct with `ts_ns`, `instrument_id`, `side`, `quantity`, `price`, `fee`, `client_order_id: Uuid`, `exchange_order_id`, `greeks_snapshot: GreeksData`
- [~] 1.10 Implement `OrderRequest` struct with `instrument_id`, `side`, `order_type`, `quantity`, `price: Option<f64>`, `priority: u32`
- [~] 1.11 Write property-based tests (proptest) for `OptionGreekValues` algebraic laws (Property 3): commutativity of Add, distributivity of Mul, additive identity

**Requirements:** 1.6, 1.7, 5.2

## Task 2: phixum-pricing — Black-Scholes Engine and IV Solver

Implement the full pricing engine: `BlackScholesReal` trait, f32/f64 compute functions, high-level API, IV solver, and vol surface.

- [~] 2.1 Implement `BlackScholesReal` trait with associated methods `splat`, `cdf`, `pdf`, `sqrt`, `exp`, `ln`, `abs`, `max`, `min`; implement for `f32` using minimax polynomial CDF approximation and for `f64` using `libm`
- [~] 2.2 Implement `compute_greeks<T: BlackScholesReal>(s, k, t, r, b, vol, is_call)` returning `Greeks<T>` with price, delta, gamma, vega, theta (per-day / 365.25), rho, itm_prob
- [~] 2.3 Implement `compute_iv_and_greeks<T: BlackScholesReal>(mkt_price, s, k, t, r, b, is_call, initial_guess)` using a single Halley-Newton step; clamp output to [1e-6, 10.0]
- [~] 2.4 Implement `black_scholes_greeks(s, r, b, vol, is_call, k, t) -> BlackScholesGreeksResult` using `compute_greeks::<f32>` internally, upcasting to f64 on output
- [~] 2.5 Implement `black_scholes_greeks_exact(s, r, b, vol, is_call, k, t) -> BlackScholesGreeksResult` using `compute_greeks::<f64>` for full precision
- [~] 2.6 Implement `imply_vol(s, r, b, is_call, k, t, price) -> f64` using the `implied-vol` crate's `ImpliedBlackVolatility` builder; return 0.0 on convergence failure
- [~] 2.7 Implement `imply_vol_and_greeks` and `refine_vol_and_greeks(s, r, b, is_call, k, t, target_price, initial_vol)` for hot-path IV refinement
- [~] 2.8 Implement `VolSurface` struct with `tenors: Vec<f64>`, `strikes: Vec<f64>`, `vols: Vec<Vec<f64>>`; implement `get_vol(strike, expiry_years) -> f64` using bilinear interpolation
- [~] 2.9 Write proptest for Property 1 (put-call parity): for any valid inputs, `call_price - put_price ≈ s*exp((b-r)*t) - k*exp(-r*t)` within 1e-3
- [~] 2.10 Write proptest for Property 2 (f32/f64 consistency): price error < 1e-4, Greek error < 1e-3
- [~] 2.11 Write proptest for Property 4 (IV round-trip): `imply_vol(price_from_vol_true) ≈ vol_true` within 1e-4 for vol_true in [0.01, 5.0]
- [~] 2.12 Write proptest for Property 5 (Halley convergence): single step within 1% relative error when initial guess within 25% of true vol
- [~] 2.13 Write proptest for Property 6 (IV solver range safety): output always in [1e-6, 10.0], never panics on adversarial inputs

**Requirements:** 1.1, 1.2, 1.3, 1.4, 1.5, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6

## Task 3: phixum-network — Infrastructure Primitives and ExchangeAdapter Trait

Implement `InfallibleMutex`, `InfallibleRwLock`, `PriorityQueue`, and the `ExchangeAdapter` trait.

- [~] 3.1 Implement `InfallibleMutex<T>` wrapping `std::sync::Mutex<T>`; `lock()` calls `.expect("infallible: lock cannot be poisoned in correct code")`; implement `new`, `lock`, `into_inner`
- [~] 3.2 Implement `InfallibleRwLock<T>` wrapping `std::sync::RwLock<T>`; `read()` and `write()` both use `.expect(...)` on acquisition
- [~] 3.3 Implement `PrioritisedItem<T: Ord>` newtype with `priority: u32` and `item: T`; implement `Ord` so higher priority sorts first (max-heap)
- [~] 3.4 Implement `PriorityQueue<T: Ord>` backed by `BinaryHeap<PrioritisedItem<T>>`; implement `push(item, priority)`, `pop() -> Option<T>`, `len()`, `is_empty()`
- [~] 3.5 Define `AdapterError` enum with variants: `ConnectionFailed`, `AuthFailed`, `SubscriptionFailed`, `OrderRejected`, `Disconnected`, `Timeout`, `Unknown(String)`
- [~] 3.6 Define `ExchangeAdapter` async trait (using `async_trait`) with methods: `connect`, `disconnect`, `subscribe_ticker`, `subscribe_order_book`, `place_order`, `cancel_order`, `amend_order`, `get_instruments`
- [~] 3.7 Define `MarketDataTick` enum with variants: `Ticker { instrument_id, bid, ask, mark_price, ts_ns }`, `DvolvUpdate { index_name, volatility, ts_ns }`, `InstrumentList(Vec<CryptoOption>)`
- [~] 3.8 Write proptest for Property 16 (priority queue ordering): dequeuing all items yields non-increasing priority order

**Requirements:** 11.1, 11.2, 11.4, 12.1

## Task 4: phixum-risk — Risk Gateway and Collateral Resource

Implement `CollateralResource`, `RiskLimits`, `RiskRejection`, and `RiskGateway`.

- [~] 4.1 Implement `CollateralResource` struct with `amount_usd: f64` and `_private: ()` sentinel; no `Clone`, no `Copy`; implement `new(amount_usd) -> Self` and `consume(self) -> f64`
- [~] 4.2 Implement `RiskLimits` struct with all limit fields; derive `Deserialize` for TOML loading; implement `Default` with sensible values
- [~] 4.3 Implement `RiskRejection` enum with variants: `DeltaLimitBreached { current, limit }`, `VegaLimitBreached { current, limit }`, `NotionalLimitBreached { notional, limit }`, `InsufficientCollateral { available, required }`, `TooManyOpenOrders { count, limit }`; implement `Display`
- [~] 4.4 Implement `RiskGateway` struct with `limits: RiskLimits`, `portfolio_greeks: InfallibleRwLock<PortfolioGreeks>`, `available_collateral: InfallibleMutex<f64>`, `open_order_counts: InfallibleMutex<HashMap<InstrumentId, usize>>`
- [~] 4.5 Implement `RiskGateway::validate_order(&self, order: &OrderRequest, collateral: CollateralResource) -> Result<CollateralResource, RiskRejection>` checking all four limit types in order
- [~] 4.6 Implement `RiskGateway::update_portfolio_greeks(&self, greeks: PortfolioGreeks)` for post-recomputation updates
- [~] 4.7 Implement `RiskGateway::release_collateral(&self, amount: f64)` called on fill or cancel
- [~] 4.8 Write proptest for Property 12 (risk gateway rejects all limit-breaching orders): for any (portfolio_greeks, order, limits), if any limit would be breached, result is Err
- [~] 4.9 Write proptest for Property 13 (collateral check correctness): rejects iff available < required

**Requirements:** 6.1, 6.2, 6.3, 6.4, 6.5, 6.6, 6.7

## Task 5: phixum-execution — Order Manager

Implement `OrderManager` with full order lifecycle: submit, amend, cancel, fill handling.

- [~] 5.1 Define `OpenOrder` struct with `client_order_id: Uuid`, `exchange_order_id: Option<String>`, `instrument_id`, `side`, `quantity`, `price`, `collateral: CollateralResource`, `submitted_at: Instant`
- [~] 5.2 Define `Position` struct with `instrument_id`, `net_quantity: f64`, `avg_entry_price: f64`, `realised_pnl: f64`
- [~] 5.3 Define `ExecutionError` enum with variants: `AdapterError(AdapterError)`, `OrderNotFound(Uuid)`, `ExchangeRejection { code: i32, message: String }`, `InsufficientMargin`
- [~] 5.4 Implement `OrderManager` struct with `open_orders: InfallibleMutex<HashMap<Uuid, OpenOrder>>`, `positions: InfallibleMutex<HashMap<InstrumentId, Position>>`, `adapter: Arc<dyn ExchangeAdapter>`, `fill_tx: tokio::sync::mpsc::Sender<FillEvent>`
- [~] 5.5 Implement `OrderManager::submit_order(&self, order: OrderRequest, collateral: CollateralResource) -> Result<Uuid, ExecutionError>`: assign UUID, store in open_orders, call adapter `place_order`, handle exchange rejection by releasing collateral
- [~] 5.6 Implement `OrderManager::amend_order(&self, client_order_id: Uuid, new_price: f64, new_qty: f64) -> Result<(), ExecutionError>` using adapter `amend_order`
- [~] 5.7 Implement `OrderManager::cancel_order(&self, client_order_id: Uuid) -> Result<(), ExecutionError>`: call adapter `cancel_order`, release `CollateralResource`, remove from open_orders
- [~] 5.8 Implement `OrderManager::handle_fill(&self, fill: FillEvent)`: update position quantity and avg price, release collateral, send FillEvent to persistence channel
- [~] 5.9 Write proptest for Property 14 (client order ID uniqueness): N submissions produce N distinct UUIDs
- [~] 5.10 Write proptest for Property 15 (fill updates position correctly): new_qty = initial_qty ± fill_qty depending on side

**Requirements:** 7.1, 7.2, 7.3, 7.4, 7.5, 7.6

## Task 6: phixum-deribit — Deribit Exchange Adapter

Implement the full Deribit adapter: HTTP instrument loading, WebSocket data feed, WebSocket execution, authentication, and reconnection logic.

- [~] 6.1 Implement `DeribitConfig` struct with all fields from design; derive `Deserialize`; implement `Default` with testnet URLs
- [~] 6.2 Implement `DeribitEnvironment` enum (`Mainnet`, `Testnet`) with `ws_url()` and `http_base_url()` methods
- [~] 6.3 Implement `DvolvUpdate` struct with `index_name`, `volatility`, `ts_event`
- [~] 6.4 Implement `DeribitAdapter` struct holding `config`, `ws_conn: Option<WsConnection>`, `pending_requests: HashMap<u64, oneshot::Sender<serde_json::Value>>`, `tick_tx: crossbeam::channel::Sender<MarketDataTick>`
- [~] 6.5 Implement `DeribitAdapter::authenticate()` sending `public/auth` JSON-RPC with `client_credentials` grant; parse access token from response
- [~] 6.6 Implement `get_instruments(underlying)` via HTTP GET to `/api/v2/public/get_instruments`; deserialise into `Vec<CryptoOption>`
- [~] 6.7 Implement WebSocket subscription: `subscribe_ticker(instrument_id)` sends `public/subscribe` with channel `ticker.{instrument_id}.100ms`; subscribe to DVOL channels `deribit_volatility_index.btc_usd` and `deribit_volatility_index.eth_usd`
- [~] 6.8 Implement the WS receive loop: deserialise incoming JSON-RPC notifications, route ticker updates and DVOL updates to `tick_tx` crossbeam channel
- [~] 6.9 Implement `place_order`, `cancel_order`, `amend_order` using `private/buy`, `private/sell`, `private/cancel`, `private/edit` JSON-RPC methods
- [~] 6.10 Implement reconnection with exponential backoff: initial 1s, max 30s, up to 10 retries; re-subscribe all active channels on reconnect; increment `phixum_ws_reconnects_total` counter
- [~] 6.11 Implement instrument refresh task: spawn a Tokio task that calls `get_instruments` every `update_instruments_interval_mins` minutes and sends updated list via `tick_tx`

**Requirements:** 4.1, 4.2, 4.6, 4.7, 7.2, 7.7, 12.2

## Task 7: phixum-strategy — Option Chain Manager and Portfolio Greeks

Implement `OptionChainManager` with live chain state, Block_STM_Greeks parallel computation, and portfolio Greeks aggregation.

- [~] 7.1 Implement `OptionChainManager` struct with `chains: InfallibleRwLock<HashMap<NaiveDate, OptionChainSlice>>`, `positions: InfallibleRwLock<HashMap<InstrumentId, (f64, f64)>>` (quantity, entry_iv), `spot_prices: InfallibleRwLock<HashMap<String, f64>>`
- [~] 7.2 Implement `OptionChainManager::update_ticker(&self, instrument_id, bid, ask, mark_price, ts_ns)`: update the correct `OptionStrikeData` entry in the matching `OptionChainSlice` within the same call
- [~] 7.3 Implement `OptionChainManager::subscribe_instruments(&self, instruments: Vec<CryptoOption>, strike_range: &StrikeRange)`: filter instruments by strike range, populate chain map, return list of instrument IDs to subscribe
- [~] 7.4 Implement `compute_portfolio_greeks_parallel(positions, spot, rate) -> PortfolioGreeks` using `rayon::par_iter()`: map each position to `GreeksData` via `black_scholes_greeks`, reduce via `PortfolioGreeks::add`
- [~] 7.5 Implement `OptionChainManager::recompute_and_publish(&self, greeks_tx: &watch::Sender<PortfolioGreeks>)`: call `compute_portfolio_greeks_parallel`, publish result, record latency histogram
- [~] 7.6 Implement per-underlying Greek tracking: maintain separate `PortfolioGreeks` for BTC and ETH positions; publish both in the aggregated result
- [~] 7.7 Write proptest for Property 9 (OptionChainSlice update idempotence): applying same update twice equals applying once
- [~] 7.8 Write proptest for Property 10 (portfolio Greeks aggregation correctness): result equals manual sum within 1e-9
- [~] 7.9 Write proptest for Property 11 (parallel equals serial): `compute_portfolio_greeks_parallel` equals serial loop within 1e-9

**Requirements:** 4.3, 4.4, 4.5, 5.1, 5.2, 5.3, 5.4, 5.5, 5.6

## Task 8: phixum-strategy — Quote Engine

Implement `QuoteEngine` with spread generation, delta skew, stale quote cancellation, and the SPSC tick loop.

- [~] 8.1 Implement `QuoteConfig` struct with `strike_range`, `half_spread_vv`, `max_delta_skew`, `delta_skew_factor`, `stale_quote_timeout_ms`; derive `Deserialize`
- [~] 8.2 Implement `QuoteEngine` struct with `pricing`, `risk`, `execution`, `chain_manager`, `config`, `tick_rx: crossbeam::channel::Receiver<MarketDataTick>`, `last_quote_ts: HashMap<InstrumentId, Instant>`, `last_iv: HashMap<InstrumentId, f64>`
- [~] 8.3 Implement `QuoteEngine::on_tick(&mut self, tick: MarketDataTick)`: dispatch to `on_ticker_update` or `on_dvol_update`
- [~] 8.4 Implement `QuoteEngine::on_ticker_update`: for each active strike in `StrikeRange`, compute `mid_iv` via `refine_vol_and_greeks` seeded with `last_iv`, apply delta skew if `|net_delta| > max_delta_skew`, compute bid/ask prices, submit orders via `RiskGateway` → `OrderManager`
- [~] 8.5 Implement delta skew logic: `skewed_mid_iv = mid_iv - delta_skew_factor * (net_delta - max_delta_skew)` when delta exceeds threshold
- [~] 8.6 Implement stale quote cancellation: on each tick, check `last_quote_ts` for instruments not updated within `stale_quote_timeout_ms`; cancel via `OrderManager::cancel_order`
- [~] 8.7 Implement `QuoteEngine::run_loop(&mut self)`: spin on `tick_rx.recv()`, call `on_tick`, record `phixum_quote_update_latency_ns` histogram, emit WARN if latency > `latency_alert_threshold_us`
- [~] 8.8 Write proptest for Property 7 (quote spread symmetry): `bid_iv + ask_iv == 2 * mid_iv` and `ask_iv - bid_iv == 2 * half_spread`
- [~] 8.9 Write proptest for Property 8 (bid strictly less than ask): for any valid inputs with half_spread > 0, bid_price < ask_price

**Requirements:** 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7

## Task 9: phixum-strategy — VolSurfaceManager, DeltaHedger, GammaScaler, CircuitBreaker

Implement the advanced strategy components from Requirement 17.

- [~] 9.1 Implement `VolSurfaceManager` struct maintaining a `VolSurface` (strike × expiry grid); implement `update(instrument_id, mark_iv, ts_ns)` to update the grid cell; implement `get_mid_iv(strike, expiry_years) -> f64` using cubic spline across strikes and linear across expiries
- [~] 9.2 Integrate `VolSurfaceManager` into `QuoteEngine`: replace per-instrument `last_iv` map with `VolSurfaceManager::get_mid_iv` for mid-IV lookup on each tick
- [~] 9.3 Implement `DeltaHedger` struct with `execution: Arc<OrderManager>`, `max_delta_skew: f64`; implement `hedge_after_fill(&self, fill: &FillEvent, net_delta: f64)`: if `|net_delta| > max_delta_skew`, submit a perpetual hedge order (BTC-PERPETUAL or ETH-PERPETUAL) to bring delta within threshold
- [~] 9.4 Implement `GammaScaler` struct; implement `scale_quantity(base_qty: f64, portfolio_gamma: f64, max_gamma: f64, scale_factor: f64) -> f64`: return `base_qty * (1.0 - scale_factor * (portfolio_gamma / max_gamma - 1.0).max(0.0))`
- [~] 9.5 Implement `CircuitBreaker` struct with configurable thresholds: `max_spread_bps`, `min_dvol`, `max_dvol`, `max_position_loss_usd`; implement `check(&self, state: &SystemState) -> CircuitBreakerStatus` returning `Open` or `Closed`; when `Open`, `QuoteEngine` skips quote submission and cancels all outstanding quotes

**Requirements:** 17.1, 17.2, 17.3

## Task 10: phixum-persistence — PostgreSQL Persistence Layer

Implement the `PersistenceLayer` with HotStuff three-phase commit, migrations, and WAL fallback.

- [~] 10.1 Write SQL migration files under `phixum-persistence/migrations/`: `001_create_fills.sql`, `002_create_pending_fills.sql`, `003_create_portfolio_greeks_snapshots.sql`, `004_create_shadow_pnl.sql` with the schema from the design document
- [~] 10.2 Implement `PersistenceLayer` struct with `pool: PgPool`; implement `new(database_url, max_pool_size) -> Result<Self>` that runs `sqlx::migrate!` before returning
- [~] 10.3 Implement `PersistenceLayer::commit_fill(&self, fill: &FillEvent) -> Result<(), PersistenceError>` using three-phase HotStuff pattern: Phase 1 INSERT into `pending_fills`, Phase 2 SELECT to confirm, Phase 3 INSERT into `fills` + DELETE from `pending_fills` in a single transaction; use `sqlx::query!` macro
- [~] 10.4 Implement `PersistenceLayer::commit_portfolio_snapshot(&self, greeks: &PortfolioGreeks) -> Result<(), PersistenceError>` inserting into `portfolio_greeks_snapshots` with nanosecond timestamp
- [~] 10.5 Implement retry logic: wrap DB writes in a loop retrying up to 3 times with exponential backoff (100ms, 200ms, 400ms); on final failure, append the serialised record to a local WAL file (`phixum-wal.jsonl`) and log CRITICAL
- [~] 10.6 Implement `PersistenceLayer::recover_pending_fills(&self) -> Result<usize>`: on startup, query `pending_fills` for any rows left from a previous crash and complete their Phase 3 commit
- [~] 10.7 Write proptest for Property 17 (SPSC channel lossless delivery): N messages sent equals N messages received in order (using crossbeam bounded channel in test)

**Requirements:** 8.1, 8.2, 8.3, 8.4, 8.5, 8.6, 8.7

## Task 11: phixum-grpc — tonic gRPC Server

Implement the protobuf definitions, tonic service, bearer token auth, and server-streaming RPCs.

- [~] 11.1 Write `phixum-grpc/proto/phixum.proto` with all message types and the `phixumService` with five RPC methods: `GetPortfolioGreeks`, `GetPositions`, `GetOptionChain`, `StreamQuotes`, `StreamPortfolioGreeks`
- [~] 11.2 Configure `build.rs` to compile the proto file with `tonic_build::compile_protos`
- [~] 11.3 Implement `phixumServiceImpl` struct with `chain_manager: Arc<OptionChainManager>`, `order_manager: Arc<OrderManager>`, `greeks_rx: watch::Receiver<PortfolioGreeks>`, `quote_tx: broadcast::Sender<QuoteUpdate>`, `allowed_tokens: Vec<String>`
- [~] 11.4 Implement bearer token auth interceptor: extract `Authorization: Bearer <token>` from gRPC metadata; return `Status::unauthenticated` if token not in `allowed_tokens`
- [~] 11.5 Implement `GetPortfolioGreeks` unary RPC: read current `PortfolioGreeks` from `greeks_rx`, map to proto response
- [~] 11.6 Implement `GetPositions` unary RPC: read positions from `OrderManager`, map to proto response
- [~] 11.7 Implement `GetOptionChain` unary RPC: look up `OptionChainSlice` by underlying and expiry from `OptionChainManager`, map to proto response
- [~] 11.8 Implement `StreamPortfolioGreeks` server-streaming RPC: subscribe to `greeks_rx` watch channel, stream updates to client as they arrive
- [~] 11.9 Implement `StreamQuotes` server-streaming RPC: subscribe to `quote_tx` broadcast channel, stream `QuoteUpdate` messages to client
- [~] 11.10 Configure TLS: if `grpc.tls_cert_path` is set in config, load certificate and enable TLS on the tonic server
- [~] 11.11 Start server on `grpc.listen_addr` (default `0.0.0.0:50051`)

**Requirements:** 9.1, 9.2, 9.3, 9.4, 9.5, 9.6

## Task 12: Observability — Prometheus Metrics and Structured Logging

Wire up all metrics, histograms, counters, and structured tracing across all crates.

- [~] 12.1 Add `prometheus` crate to `phixum-node`; register and expose metrics HTTP endpoint on `observability.metrics_port` (default 9090) using `hyper`
- [~] 12.2 Define and register latency histograms with P50/P95/P99 buckets: `phixum_quote_update_latency_ns`, `phixum_greeks_computation_latency_ns`, `phixum_order_roundtrip_latency_ns`
- [~] 12.3 Define and register counters: `phixum_fills_total`, `phixum_orders_submitted_total`, `phixum_orders_rejected_by_risk_total`, `phixum_ws_reconnects_total`
- [~] 12.4 Instrument `QuoteEngine::on_tick`: record `phixum_quote_update_latency_ns` using `std::time::Instant`; emit WARN log if latency > `latency_alert_threshold_us`
- [~] 12.5 Instrument `OptionChainManager::recompute_and_publish`: record `phixum_greeks_computation_latency_ns`
- [~] 12.6 Instrument `OrderManager::submit_order` and fill receipt: record `phixum_order_roundtrip_latency_ns`; increment `phixum_orders_submitted_total` and `phixum_fills_total`
- [~] 12.7 Increment `phixum_orders_rejected_by_risk_total` in `RiskGateway::validate_order` on rejection
- [~] 12.8 Increment `phixum_ws_reconnects_total` in `DeribitAdapter` reconnection handler
- [~] 12.9 Configure `tracing-subscriber` in `phixum-node` with JSON formatter; read log level from `phixum_LOG` env var; add `instrument` spans to all major async functions

**Requirements:** 10.1, 10.2, 10.3, 10.4, 10.5, 10.6

## Task 13: phixum-node — Configuration, Wiring, and Entry Point

Implement config loading, system wiring, CPU pinning, and graceful shutdown.

- [~] 13.1 Implement `phixumConfig` struct with nested sections: `deribit: DeribitConfig`, `strategy: StrategyConfig`, `risk: RiskLimits`, `persistence: PersistenceConfig`, `grpc: GrpcConfig`, `observability: ObservabilityConfig`; derive `Deserialize`
- [~] 13.2 Implement `phixumConfig::load(path: &str) -> Result<Self>`: read TOML file, apply `phixum_`-prefixed environment variable overrides using `config` crate or manual env scan; collect all validation errors and return them together rather than failing on first
- [~] 13.3 Implement `phixumConfig::validate(&self) -> Result<(), Vec<ConfigError>>`: check all required fields are non-empty, numeric ranges are valid, listen addresses parse correctly
- [~] 13.4 Implement system wiring in `main()`: construct all components in dependency order (model → pricing → network → risk → execution → deribit → strategy → persistence → grpc → ml), wire channels, start all Tokio tasks
- [~] 13.5 Implement CPU pinning: if `observability.cpu_pinning = true`, use `core_affinity` crate to pin the WS data task to core 0 and the Quote Engine task to core 1
- [~] 13.6 Implement graceful shutdown: listen for `SIGTERM` and `SIGINT` via `tokio::signal`; on signal, cancel all outstanding quotes, flush persistence channel, close WebSocket connections, then exit
- [~] 13.7 Write `config/default.toml` with all default values from the design document

**Requirements:** 13.1, 13.2, 11.3

## Task 14: phixum-ml — MLOps Pipeline

Implement `FeatureExtractor`, `SpreadOptimiser`, `RegimeClassifier`, `ModelRegistry`, `StrategyParams`, and `ShadowMode`.

- [~] 14.1 Implement `FeatureExtractor` struct with `pool: PgPool`; implement `extract(lookback_days: u32) -> Result<Vec<FillFeatureRow>>` querying `fills` and `portfolio_greeks_snapshots` to produce per-fill feature rows: `strike_moneyness`, `time_to_expiry`, `realised_vol_1h`, `dvol_at_fill`, `net_delta_at_fill`, `spread_at_fill`, `fill_side`, `pnl_1h_after_fill`
- [~] 14.2 Implement `RegimeClassifier`: classify current market into `LowVol` (DVOL < 40), `MedVol` (40–80), `HighVol` (≥ 80); implement `classify(dvol: f64) -> Regime`; implement `get_params(regime: Regime) -> StrategyParams` returning pre-configured params per regime
- [~] 14.3 Implement `StrategyParams` struct with `half_spread_vv`, `delta_skew_factor`, `max_delta_skew`; implement `Default` matching TOML defaults
- [~] 14.4 Implement `ModelRegistry` struct with `s3_client: aws_sdk_s3::Client`, `bucket: String`, `env: String`; implement `push(model_name, version, artefact_bytes)`, `pull(model_name, version) -> Result<Vec<u8>>`, `latest_version(model_name) -> Result<String>`, `rollback(model_name, version)`
- [~] 14.5 Implement `SpreadOptimiser`: train a gradient-boosted regression model (via `lightgbm` bindings or `pyo3` Python subprocess) on `FeatureExtractor` output; implement `predict(features: &FillFeatureRow) -> f64` returning optimal `half_spread_vv`; implement `train(data: &[FillFeatureRow]) -> Result<Self>`
- [~] 14.6 Implement ML params refresh task: spawn a Tokio task that runs every `ml.refresh_interval_secs` (default 3600); load latest `StrategyParams` from `ModelRegistry` or `RegimeClassifier`; publish via `tokio::sync::watch::Sender<StrategyParams>` to `QuoteEngine`
- [~] 14.7 Implement `ShadowMode` struct; implement `simulate_tick(&self, tick: &MarketDataTick, ml_params: &StrategyParams, live_params: &StrategyParams)`: compute hypothetical quotes using `ml_params`, compute PnL difference vs live, write to `shadow_pnl` table via `PersistenceLayer`

**Requirements:** 16.1, 16.2, 16.3, 16.4, 16.5, 16.8

## Task 15: phixum-research — Backtest CLI and Model Training

Implement the `phixum-research` binary crate with backtest engine, model training, evaluation, and promotion CLI.

- [~] 15.1 Set up `phixum-research` as a binary crate with `clap` CLI; define subcommands: `backtest`, `train`, `evaluate`, `promote`
- [~] 15.2 Implement `BacktestEngine`: read historical fills from Parquet files (using `polars` or `arrow2`); replay ticks through `QuoteEngine` logic in simulation mode (no live orders); record hypothetical fills, PnL, fill rate, average spread captured
- [~] 15.3 Implement `backtest` subcommand: accept `--start-date`, `--end-date`, `--params-file` args; run `BacktestEngine`; print summary: Sharpe ratio, total PnL, fill rate, max drawdown
- [~] 15.4 Implement `train` subcommand: call `FeatureExtractor::extract` against the staging database; call `SpreadOptimiser::train`; save model artefact to `ModelRegistry` with auto-incremented version
- [~] 15.5 Implement `evaluate` subcommand: load a model version from `ModelRegistry`; run backtest with ML-predicted params; print Sharpe ratio and comparison vs baseline
- [~] 15.6 Implement `promote` subcommand: accept `--model-name`, `--version`, `--env` args; call `ModelRegistry::push` to copy the artefact to the production S3 path; print confirmation

**Requirements:** 16.6

## Task 16: AWS Infrastructure — Terraform, EKS, RDS, ECR

Write all Terraform modules and environment configurations for AWS deployment.

- [~] 16.1 Write `infra/terraform/backend.tf`: S3 backend with DynamoDB locking; parameterise bucket name and table name
- [~] 16.2 Write `infra/terraform/modules/vpc/`: VPC with public and private subnets across 2 AZs, NAT gateway, route tables
- [~] 16.3 Write `infra/terraform/modules/eks/`: EKS cluster with managed node group (t3.xlarge, min 2 / max 6 nodes); IRSA for pod identity; configure `aws-auth` ConfigMap
- [~] 16.4 Write `infra/terraform/modules/rds/`: RDS PostgreSQL 16 instance; Multi-AZ for production, single-AZ for staging; parameter group with `max_connections = 200`; store password in Secrets Manager
- [~] 16.5 Write `infra/terraform/modules/ecr/`: ECR repository for `phixum`; lifecycle policy to keep last 10 images
- [~] 16.6 Write `infra/terraform/modules/iam/`: IAM role for EKS pods (IRSA) with least-privilege policies for ECR pull, Secrets Manager read, S3 read/write (model registry bucket), CloudWatch metrics
- [~] 16.7 Write `infra/terraform/environments/staging.tfvars` and `production.tfvars` with environment-specific values
- [~] 16.8 Write `infra/k8s/hpa.yaml`: `HorizontalPodAutoscaler` scaling on CPU (70%) and custom metric `phixum_quote_update_latency_ns` (P99 < 1ms)
- [~] 16.9 Write `infra/k8s/pdb.yaml`: `PodDisruptionBudget` with `minAvailable: 1`
- [~] 16.10 Write `infra/k8s/network-policy.yaml`: `NetworkPolicy` restricting ingress to gRPC port (50051) only from within cluster namespace
- [~] 16.11 Write `infra/grafana/dashboards/phixum-overview.json`: Grafana dashboard with panels for quote latency P99, Greeks computation latency, fills/s, WS reconnects, risk rejections

**Requirements:** 15.1, 15.2, 15.3, 15.6, 15.7

## Task 17: CI/CD and Deployment Pipelines

Write all GitHub Actions workflows: CI, Docker build + ECR push + Terraform deploy, and ML training pipeline.

- [~] 17.1 Write `.github/workflows/ci.yml`: trigger on every push and PR; jobs: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --workspace`, `cargo build --release`; cache `~/.cargo` and `target/` between runs
- [~] 17.2 Write `Dockerfile`: multi-stage build — `rust:1.82-slim` builder stage running `cargo build --release`; `debian:bookworm-slim` runtime stage copying only the binary and `config/`; final image must be under 100 MB
- [~] 17.3 Write `.github/workflows/deploy.yml`: on merge to `main` — build Docker image, push to ECR with `git sha` tag, run `terraform plan` (staging), run `terraform apply` (staging); on manual trigger with `env=production` — run `terraform apply` (production)
- [~] 17.4 Write `.github/workflows/ml-train.yml`: weekly schedule (Monday 02:00 UTC); pull last 30 days of fills from staging RDS; run `phixum-research train`; run `phixum-research evaluate`; if Sharpe improves > 5%, run `phixum-research promote --env staging`
- [~] 17.5 Write `helm/phixum/Chart.yaml` with `apiVersion: v2`, `name: phixum`, `version: 0.1.0`
- [~] 17.6 Write `helm/phixum/values.yaml` with defaults: `image.repository`, `image.tag`, `replicaCount: 1`, `config` section mirroring `default.toml` structure
- [~] 17.7 Write `helm/phixum/templates/deployment.yaml`: `Deployment` mounting `config/default.toml` from a `ConfigMap`; set `phixum_DERIBIT_API_KEY` and `phixum_DERIBIT_API_SECRET` from Kubernetes `Secret`

**Requirements:** 13.3, 13.4, 13.5, 15.4, 16.7

## Task 18: Code Quality, Documentation, and ARCHITECTURE.md

Ensure the codebase meets mentorship-grade quality standards.

- [~] 18.1 Add doc comments to every public function and type in every crate: purpose, parameters, return value, and any invariants
- [~] 18.2 Add inline rationale comments to every non-obvious design decision (e.g., `// f32 hot-path: 4x faster than f64 per nautilus benchmark, <1e-4 error acceptable for quoting`)
- [~] 18.3 Write `ARCHITECTURE.md` at workspace root: crate dependency graph (ASCII or Mermaid), system data flow diagram, key design decisions with rationale (f32/f64 split, Halley iteration, crossbeam SPSC, Rayon Block-STM, HotStuff commit, CollateralResource Move-VM pattern)
- [~] 18.4 Run `cargo clippy -- -D warnings` across the workspace and fix all warnings
- [~] 18.5 Run `cargo fmt` across the workspace to ensure zero formatting violations
- [~] 18.6 Configure `cargo-tarpaulin` in CI; verify ≥ 80% line coverage per crate; add coverage report step to `ci.yml`
- [~] 18.7 Write remaining property-based tests to cover all 17 correctness properties defined in the design document; ensure each property test is labelled with its property number in a doc comment

**Requirements:** 14.1, 14.2, 14.3, 14.4, 14.5, 14.6
