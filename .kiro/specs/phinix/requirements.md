# Requirements Document

## Introduction

**phixum** is a production-grade, Rust-native options trading engine targeting Keyrock's three open engineering roles simultaneously: Technical Lead (Rust), Engineering Lead: Options, and Head of Engineering: Options. It demonstrates mastery of every technical requirement across all three roles in a single, cohesive codebase.

phixum is a systematic options market-making platform for crypto derivatives. It connects to Deribit (with a multi-exchange adapter trait for Bybit, OKX), maintains a live option chain, computes Black-Scholes Greeks in real-time, generates two-sided quotes, enforces risk limits, persists every fill to PostgreSQL, and exposes a gRPC API for quant/risk consumers — all in Rust, all production-grade.

A core architectural principle is **lock-free reads on all hot paths**. All shared state that is read frequently (market data, Greeks, positions, quotes) is published via event-driven pub/sub channels or atomic snapshot pointers (`arc-swap`/`ArcSwap`). Readers never acquire a lock; writers publish new snapshots atomically. Locks (`Infallible_Mutex`) are used only for write serialisation on low-frequency state mutations (risk limit updates, config reloads). This eliminates read-side contention and ensures the quote update path is never blocked by a writer.

The codebase is structured as a Cargo workspace with ten crates, each mapping to a team ownership boundary (Tech Lead pattern). It draws directly from two reference codebases: the Facebook/Diem blockchain (Block-STM parallel executor, DiemBFT/HotStuff consensus, diem-infallible Mutex wrappers, shared-mempool priority queue, diem-metrics observability) and NautilusTrader v0.58 (nautilus-model Greeks types, Black-Scholes engine, OptionChainSlice, CryptoOption, Deribit adapter).

---

## Glossary

- **phixum**: The trading engine system described in this document.
- **Pricing_Engine**: The crate (`phixum-pricing`) responsible for Black-Scholes price and Greeks computation.
- **IV_Solver**: The implied volatility solver within `phixum-pricing`, using Halley iteration.
- **Option_Chain_Manager**: The component within `phixum-strategy` that maintains live `OptionChainSlice` state per expiry.
- **Quote_Engine**: The automated quoting component within `phixum-strategy` that generates two-sided bid/ask quotes.
- **Risk_Gateway**: The component within `phixum-risk` that validates orders against position limits before submission.
- **Order_Manager**: The component within `phixum-execution` that tracks open orders, fills, and positions.
- **Deribit_Adapter**: The crate (`phixum-deribit`) that implements the exchange adapter trait for Deribit.
- **Exchange_Adapter**: The trait in `phixum-network` that all exchange connectors must implement.
- **Persistence_Layer**: The crate (`phixum-persistence`) that writes fills and snapshots to PostgreSQL via sqlx.
- **gRPC_Server**: The crate (`phixum-grpc`) that exposes live Greeks, positions, and quotes via tonic.
- **Infallible_Mutex**: A Mutex wrapper (from `phixum-network`) that panics with a structured error on lock poisoning rather than propagating a poisoned state — drawn from `diem-infallible`.
- **Collateral_Resource**: A non-copyable Rust type in `phixum-risk` representing allocated margin — drawn from Move-VM resource semantics.
- **OptionGreekValues**: The core Greeks struct (delta, gamma, vega, theta, rho) — drawn from `nautilus-model`.
- **GreeksData**: Per-instrument Greeks with full context (strike, expiry, underlying price, IV) — drawn from `nautilus-model`.
- **PortfolioGreeks**: Aggregated net Greeks across all open positions — drawn from `nautilus-model`.
- **OptionChainSlice**: A point-in-time snapshot of an option series keyed by strike — drawn from `nautilus-model`.
- **CryptoOption**: The instrument type for a crypto option contract — drawn from `nautilus-model`.
- **BlackScholesGreeksResult**: The output of a single Black-Scholes computation (price, vol, delta, gamma, vega, theta, itm_prob).
- **DVOL**: Deribit Volatility Index — the exchange-published implied volatility index for BTC or ETH.
- **StrikeRange**: An enum (Fixed, AtmRelative, AtmPercent) controlling which strikes the Quote_Engine quotes.
- **Block_STM_Greeks**: The parallel Greeks computation pattern in `phixum-strategy`, inspired by Diem's Block-STM parallel executor.
- **HotStuff_Commit**: The three-phase trade log commit pattern in `phixum-persistence`, inspired by DiemBFT/HotStuff.
- **SPSC_Channel**: Single-producer single-consumer crossbeam channel used between the network thread and the pricing/matching engine.
- **Priority_Queue**: A `BinaryHeap`-backed ingestion queue in `phixum-network` that prioritises liquidation orders over retail orders — drawn from Diem's shared-mempool.
- **phixum-ml**: The machine learning crate providing `SpreadOptimiser`, `RegimeClassifier`, `ModelRegistry`, and `ShadowMode` for continuous strategy improvement.
- **phixum-research**: The CLI binary crate for backtesting, model training, evaluation, and promotion.
- **VolSurfaceManager**: The component within `phixum-strategy` that maintains a full IV surface (strike × expiry grid) via spline interpolation.
- **DeltaHedger**: The component that submits perpetual hedge orders after fills to maintain delta neutrality.
- **CircuitBreaker**: The safety component that halts quoting when market conditions breach configurable thresholds.
- **RegimeClassifier**: The ML component that classifies market regime (LowVol/MedVol/HighVol) to select pre-trained strategy parameters.
- **ModelRegistry**: The S3-backed store for versioned ML model artefacts with rollback support.
- **ShadowMode**: A parallel simulation mode that logs hypothetical ML-parameter PnL without submitting orders.
- **BacktestEngine**: The Parquet-based historical replay engine in `phixum-research` for strategy evaluation.
- **AWS_Infra**: Terraform modules under `infra/terraform/` for EKS, RDS, ECR, IAM, and Secrets Manager.
- **ArcSwap**: The `arc-swap` crate's `ArcSwap<T>` type — an atomically swappable `Arc<T>` that allows lock-free reads via `load()` while a single writer publishes a new snapshot via `store()`. Used for all frequently-read shared state (OptionChainSlice, PortfolioGreeks, StrategyParams).
- **EventBus**: A broadcast channel (`tokio::sync::broadcast` or `crossbeam::channel`) used to fan out events (FillEvent, TickEvent, GreeksUpdate) to multiple subscribers without any subscriber blocking another.
- **TickEvent**: A market data event published by the Deribit_Adapter to the EventBus on every WebSocket ticker message.
- **FillEvent**: An execution event published by the Order_Manager to the EventBus when a fill is confirmed by the exchange.
- **GreeksUpdate**: An event published by the Option_Chain_Manager to the EventBus after every portfolio Greeks recomputation.
- **QuoteUpdate**: An event published by the Quote_Engine to the EventBus after every quote cycle, consumed by the gRPC_Server and Persistence_Layer.
- **InMemoryMatchingCore**: The pure in-memory order book in `phixum-execution` using `BTreeMap` + `SmallVec` for price-time priority matching — drawn from NautilusTrader's `OrderMatchingCore`.
- **InMemoryMatchingEngine**: The in-memory execution engine that wraps `InMemoryMatchingCore` and processes market data events to generate fills without network round-trips.
- **SandboxExecutionClient**: The paper-trading execution client that implements `ExchangeAdapter` using `InMemoryMatchingEngine`, enabling live paper trading and backtesting with no changes to the core trading engine.
- **InflightCommand**: A timestamped command in the `BinaryHeap` latency queue of `InMemoryMatchingEngine`, deferred until the simulated clock advances past its arrival time — drawn from NautilusTrader's `SimulatedExchange`.
- **LatencyModel**: A pluggable trait on `InMemoryMatchingEngine` providing nanosecond insert/update/delete latencies for realistic fill simulation — drawn from NautilusTrader's `LatencyModel`.
- **StaticLatencyModel**: A fixed-latency implementation of `LatencyModel` with configurable `base_latency_nanos` added to each operation type.

---

## Requirements

### Requirement 1: Options Pricing Engine

**User Story:** As a quant engineer at Keyrock, I want a fast and accurate Black-Scholes pricing engine, so that I can compute option prices and Greeks for any crypto option in real-time.

#### Acceptance Criteria

1. WHEN a caller provides spot price, strike, time-to-expiry (years), risk-free rate, cost-of-carry, implied volatility, and option kind (call/put), THE Pricing_Engine SHALL compute and return a `BlackScholesGreeksResult` containing price, delta, gamma, vega, theta, and in-the-money probability.
2. THE Pricing_Engine SHALL use `f32` arithmetic for the hot-path Greeks computation (`compute_greeks::<f32>`) and return results upcast to `f64`, achieving a price error of less than 1e-4 relative to the exact `f64` Black-Scholes formula.
3. THE Pricing_Engine SHALL expose an exact `f64` implementation (`black_scholes_greeks_exact`) for risk aggregation and reconciliation where higher precision is required.
4. WHEN computing theta, THE Pricing_Engine SHALL express it as per-calendar-day decay (divided by 365.25).
5. WHEN computing vega, THE Pricing_Engine SHALL express it as the price change per 1% move in implied volatility (multiplied by 0.01).
6. THE Pricing_Engine SHALL implement the `HasGreeks` trait on `BlackScholesGreeksResult`, `GreeksData`, and `PortfolioGreeks` to allow uniform Greek access across all types.
7. THE Pricing_Engine SHALL implement `Add` and `Mul<f64>` on `OptionGreekValues` to support portfolio aggregation without heap allocation.

### Requirement 2: Implied Volatility Solver

**User Story:** As a quant engineer at Keyrock, I want to solve for implied volatility from a market price, so that I can maintain a live volatility surface from exchange quotes.

#### Acceptance Criteria

1. WHEN a caller provides a market price, spot, strike, expiry, rate, cost-of-carry, and option kind, THE IV_Solver SHALL return the implied volatility as an `f64` in the range [1e-6, 10.0].
2. THE IV_Solver SHALL implement a full convergence solver (`imply_vol`) using the `implied-vol` crate's `ImpliedBlackVolatility` builder for robust convergence across all moneyness levels.
3. THE IV_Solver SHALL implement a single-step Halley refinement solver (`compute_iv_and_greeks::<f32>`) that, given an initial guess within 25% of the true volatility, achieves less than 1% relative error in a single iteration. WHEN the initial guess is outside the 25% proximity bound, THE IV_Solver SHALL fall back to the full convergence solver (`imply_vol`) rather than returning an inaccurate result.
4. WHEN the full convergence solver fails to converge, THE IV_Solver SHALL return 0.0 rather than panicking.
5. WHEN the Halley solver produces a volatility below 1e-6 or above 10.0, THE IV_Solver SHALL clamp the result to [1e-6, 10.0] to prevent downstream division-by-zero errors.
6. THE IV_Solver SHALL expose `refine_vol_and_greeks` for use in the Quote_Engine hot-path, accepting an initial guess from the previous tick's IV to minimise iteration count.

### Requirement 3: Automated Quoting

**User Story:** As a market maker at Keyrock, I want the system to automatically generate and update two-sided quotes for a configurable set of strikes and expiries, so that I can provide continuous liquidity on the Deribit options market.

#### Acceptance Criteria

1. WHEN a market data tick (spot price update or DVOL update) is received, THE Quote_Engine SHALL recompute bid/ask quotes for all active strikes within the configured `StrikeRange` and publish updated quotes within 1 millisecond.
2. THE Quote_Engine SHALL generate bid and ask prices by applying a configurable half-spread (in volatility points) around the mid implied volatility: `bid_iv = mid_iv - half_spread_vv`, `ask_iv = mid_iv + half_spread_vv`.
3. THE Quote_Engine SHALL convert bid/ask IVs to prices using the Pricing_Engine and submit limit orders to the Deribit_Adapter.
4. WHEN the net portfolio delta exceeds the configured `max_delta_skew` threshold, THE Quote_Engine SHALL skew the mid-IV by a configurable `delta_skew_factor` to lean the quotes toward delta neutrality.
5. THE Quote_Engine SHALL support `StrikeRange::Fixed`, `StrikeRange::AtmRelative`, and `StrikeRange::AtmPercent` to control which strikes are quoted.
6. WHEN a quoted instrument's market data has not been updated for more than a configurable `stale_quote_timeout_ms`, THE Quote_Engine SHALL cancel the outstanding quote for that instrument.
7. THE Quote_Engine SHALL receive market data ticks as `TickEvent` messages from the EventBus via a dedicated crossbeam SPSC channel (capacity 4096), maintaining zero-allocation and zero-lock-acquisition on the hot path.
8. THE Quote_Engine SHALL read the current `OptionChainSlice` and `PortfolioGreeks` via `ArcSwap::load()` — a lock-free atomic pointer load — rather than acquiring any mutex. Writers (Option_Chain_Manager) publish new snapshots via `ArcSwap::store()` after each update cycle.

### Requirement 4: Option Chain Subscription and Management

**User Story:** As a market maker at Keyrock, I want to subscribe to the full Deribit option chain for BTC and ETH, so that I can maintain a live view of all available strikes and expiries.

#### Acceptance Criteria

1. WHEN phixum starts, THE Deribit_Adapter SHALL load all active option instruments for the configured underlyings (BTC, ETH) via the Deribit HTTP API and populate the instrument registry.
2. THE Deribit_Adapter SHALL refresh the instrument list every 60 minutes to pick up newly listed strikes and expiries.
3. WHEN the instrument list is loaded, THE Option_Chain_Manager SHALL subscribe to the Deribit WebSocket ticker channel for each instrument in the configured `StrikeRange`.
4. THE Option_Chain_Manager SHALL maintain one `OptionChainSlice` per expiry date, keyed by strike price, containing the latest quote and exchange-provided Greeks for each call and put.
5. WHEN a ticker update is received for an instrument, THE Option_Chain_Manager SHALL update the corresponding `OptionStrikeData` entry in the `OptionChainSlice` within the same event loop iteration, then atomically publish the new snapshot via `ArcSwap::store()` so that all readers (Quote_Engine, gRPC_Server) see the update without acquiring any lock.
6. THE Deribit_Adapter SHALL subscribe to the `deribit_volatility_index.btc_usd` and `deribit_volatility_index.eth_usd` WebSocket channels and publish `DvolvUpdate` events to the EventBus.
7. WHEN the WebSocket connection is lost, THE Deribit_Adapter SHALL attempt reconnection with exponential backoff (initial 1s, max 30s, up to 10 retries) and re-subscribe to all active channels upon reconnection.

### Requirement 5: Portfolio Greeks Aggregation

**User Story:** As a risk manager at Keyrock, I want to see the net Greeks across all open positions in real-time, so that I can monitor and manage portfolio-level risk.

#### Acceptance Criteria

1. WHEN a fill is received, THE Order_Manager SHALL update the position for the filled instrument and trigger a portfolio Greeks recomputation.
2. THE Option_Chain_Manager SHALL compute `PortfolioGreeks` by summing `quantity * GreeksData` across all open positions, where `GreeksData` is computed using the current spot price and the position's **current** implied volatility sourced from the live `OptionChainSlice` (not the IV at the time of entry).
3. THE Option_Chain_Manager SHALL use Block_STM_Greeks parallel computation: partition the open positions across `num_cpus::get()` Rayon threads, compute per-position Greeks in parallel, and reduce to a single `PortfolioGreeks` via `Add`. The Rayon thread pool is separate from the CPU-pinned network and pricing threads (Requirement 11.3); CPU pinning applies only to those two dedicated threads and does not conflict with Rayon's work-stealing pool.
4. THE Option_Chain_Manager SHALL complete a full portfolio Greeks recomputation for up to 500 open positions within 10 milliseconds on a 4-core machine.
5. THE Option_Chain_Manager SHALL publish the updated `PortfolioGreeks` by atomically storing a new `Arc<PortfolioGreeks>` snapshot via `ArcSwap::store()`, then broadcasting a `GreeksUpdate` event on the EventBus. The gRPC_Server and Risk_Gateway subscribe to `GreeksUpdate` events and read the latest snapshot via `ArcSwap::load()` — no lock is acquired on the read path.
6. THE Option_Chain_Manager SHALL track net delta, gamma, vega, theta, and rho separately for BTC-underlying and ETH-underlying positions.

### Requirement 6: Risk Gateway

**User Story:** As a risk manager at Keyrock, I want all orders to pass through a risk gateway before submission, so that the system never breaches position limits or margin requirements.

#### Acceptance Criteria

1. WHEN an order is submitted by the Quote_Engine, THE Risk_Gateway SHALL validate it against the following limits before forwarding to the Order_Manager: max net delta per underlying, max net vega per underlying, max notional per order, max open orders per instrument.
2. IF an order would cause any risk limit to be breached, THEN THE Risk_Gateway SHALL reject the order, log the rejection with the specific limit breached, and return an `Err(RiskRejection)` to the caller.
3. THE Risk_Gateway SHALL perform a pre-trade margin check by computing the incremental margin requirement of the new order and verifying that available `Collateral_Resource` is sufficient. WHEN phixum starts, THE Risk_Gateway SHALL initialise the `Collateral_Resource` balance by querying the exchange account summary via the `ExchangeAdapter::get_account_summary` method, falling back to the value configured in `risk.initial_collateral_usd` in the TOML config if the exchange query fails.
4. THE Risk_Gateway SHALL represent available collateral as a `Collateral_Resource` — a non-copyable Rust struct that can only be moved, not cloned — preventing double-spend of margin (Move-VM pattern).
5. WHEN collateral is allocated to an order, THE Risk_Gateway SHALL move the `Collateral_Resource` into the order record, making it unavailable for any other order until the order is filled or cancelled.
6. ALL shared state within the Risk_Gateway SHALL be protected by `Infallible_Mutex` wrappers, ensuring that a panicking thread cannot leave the risk state in a poisoned condition.
7. THE Risk_Gateway SHALL expose risk limit configuration via the TOML config file, allowing limits to be updated without recompilation.

### Requirement 7: Order Execution

**User Story:** As a market maker at Keyrock, I want to submit, amend, and cancel limit orders on Deribit via WebSocket, so that I can maintain live quotes on the exchange.

#### Acceptance Criteria

1. WHEN the Quote_Engine submits a new order, THE Order_Manager SHALL assign a client order ID, record the order in the open orders map, and forward it to the Deribit_Adapter for submission via the Deribit JSON-RPC v2 WebSocket API.
2. THE Deribit_Adapter SHALL submit orders using the `private/buy` or `private/sell` JSON-RPC method over the authenticated WebSocket connection.
3. WHEN a fill notification is received from Deribit, THE Order_Manager SHALL update the position, release the associated `Collateral_Resource`, and publish a `FillEvent` to the Persistence_Layer and the Option_Chain_Manager.
4. WHEN an existing quote needs to be updated, THE Order_Manager SHALL use the Deribit `private/edit` method to amend the price and quantity in a single round-trip rather than cancel-and-replace.
5. WHEN an order is cancelled (by the Quote_Engine or due to a stale quote timeout), THE Order_Manager SHALL use the Deribit `private/cancel` method and release the associated `Collateral_Resource`.
6. THE Order_Manager SHALL handle Deribit error responses (e.g., insufficient margin, instrument not found) by logging the error, releasing the `Collateral_Resource`, and notifying the Quote_Engine.
7. THE Deribit_Adapter SHALL authenticate the WebSocket connection using the `public/auth` JSON-RPC method with client credentials loaded from AWS Secrets Manager in production (Requirement 15.5), falling back to the TOML config or `phixum_DERIBIT_API_KEY` / `phixum_DERIBIT_API_SECRET` environment variables in non-production environments.

### Requirement 8: Trade Persistence

**User Story:** As a system operator at Keyrock, I want every fill and position snapshot to be written to PostgreSQL, so that I have a complete audit trail and can reconstruct positions after a restart.

#### Acceptance Criteria

1. WHEN a `FillEvent` is received, THE Persistence_Layer SHALL write a row to the `fills` table containing: fill timestamp (nanoseconds), instrument ID, side, quantity, price, fee, client order ID, exchange order ID, and the full `GreeksData` snapshot at the time of fill.
2. THE Persistence_Layer SHALL write fill records using sqlx async queries with compile-time query checking (`sqlx::query!` macro).
3. THE Persistence_Layer SHALL write `PortfolioGreeks` snapshots to the `portfolio_greeks_snapshots` table after every portfolio recomputation, with a nanosecond timestamp.
4. WHEN phixum starts, THE Persistence_Layer SHALL run all pending database migrations using `sqlx::migrate!` before accepting any orders.
5. THE Persistence_Layer SHALL implement a three-phase commit pattern (HotStuff_Commit) for fill records: write to a `pending_fills` staging table, confirm the write, then move to the `fills` table — ensuring zero data loss on process crash between write and confirm. WHEN phixum starts, THE Persistence_Layer SHALL sweep the `pending_fills` table for any orphaned rows (written but not yet promoted) and replay them into the `fills` table before accepting new orders.
6. THE Persistence_Layer SHALL use a connection pool (sqlx `PgPool`) with a configurable maximum pool size (default 10) to avoid connection exhaustion under high fill rates.
7. WHEN a database write fails, THE Persistence_Layer SHALL retry up to 3 times with exponential backoff before logging a critical error and appending the record to a local write-ahead log file (`phixum-wal.log`). WHEN phixum starts, THE Persistence_Layer SHALL replay any records present in `phixum-wal.log` into the database before accepting new orders, then truncate the file on successful replay.

### Requirement 9: gRPC API

**User Story:** As a quant researcher at Keyrock, I want to query live Greeks, positions, and quotes via a gRPC API, so that I can consume real-time data in my research tools and risk dashboards.

#### Acceptance Criteria

1. THE gRPC_Server SHALL expose a `phixumService` with the following RPC methods: `GetPortfolioGreeks`, `GetPositions`, `GetOptionChain`, `StreamQuotes`, `StreamPortfolioGreeks`.
2. THE gRPC_Server SHALL implement `StreamQuotes` and `StreamPortfolioGreeks` as server-streaming RPCs, pushing updates to connected clients whenever the Quote_Engine or Option_Chain_Manager publishes new data.
3. THE gRPC_Server SHALL be implemented using the `tonic` crate with protobuf definitions in `phixum-grpc/proto/phixum.proto`.
4. THE gRPC_Server SHALL authenticate clients using a bearer token passed in the gRPC metadata, validated against a configurable list of allowed tokens in the TOML config.
5. WHEN a client calls `GetOptionChain`, THE gRPC_Server SHALL return the current `OptionChainSlice` for the requested underlying and expiry, including per-strike bid/ask prices and Greeks.
6. THE gRPC_Server SHALL listen on a configurable host:port (default `0.0.0.0:50051`) and support TLS via a configurable certificate path.

### Requirement 10: Observability

**User Story:** As a system operator at Keyrock, I want Prometheus metrics and structured logs for all critical paths, so that I can monitor latency, throughput, and system health in production.

#### Acceptance Criteria

1. THE phixum system SHALL expose a Prometheus metrics endpoint on a configurable port (default 9090) using the `prometheus` crate.
2. THE phixum system SHALL record the following latency histograms with P50/P95/P99 buckets: `phixum_quote_update_latency_ns` (market data tick to quote submission), `phixum_greeks_computation_latency_ns` (per portfolio recomputation), `phixum_order_roundtrip_latency_ns` (order submission to exchange acknowledgement).
3. THE phixum system SHALL record the following counters: `phixum_fills_total`, `phixum_orders_submitted_total`, `phixum_orders_rejected_by_risk_total`, `phixum_ws_reconnects_total`.
4. THE phixum system SHALL use the `tracing` crate with `tracing-subscriber` for structured JSON logging, with configurable log level via the `phixum_LOG` environment variable.
5. WHEN a latency measurement exceeds a configurable `latency_alert_threshold_us` (default 5000 µs), THE phixum system SHALL emit a `WARN` log entry with the measurement and the component name.
6. THE phixum system SHALL record nanosecond-resolution timestamps using `std::time::Instant` for all hot-path measurements, consistent with the `diem-metrics` approach of high-resolution telemetry.

### Requirement 11: Low-Latency Infrastructure

**User Story:** As a technical lead at Keyrock, I want the system's internal data paths to use lock-free channels and parallel computation, so that the system can handle 1000+ quote updates per second without dropping ticks.

#### Acceptance Criteria

1. THE phixum system SHALL use crossbeam bounded SPSC channels (capacity 4096) between the Deribit_Adapter network thread and the Quote_Engine processing thread, ensuring zero heap allocation on the hot path.
2. THE phixum system SHALL use a `BinaryHeap`-backed Priority_Queue for ingesting orders from multiple sources, assigning higher priority to liquidation orders (priority 100) over retail market-making orders (priority 10) — drawn from Diem's shared-mempool `PriorityIndex`.
3. THE phixum system SHALL pin the network receive thread and the Greeks computation thread to dedicated CPU cores using the `core_affinity` crate when `cpu_pinning = true` is set in the config.
4. ALL `Mutex` and `RwLock` instances protecting shared trading state SHALL use `Infallible_Mutex` wrappers that call `expect("infallible: lock cannot be poisoned in correct code")` on acquisition, consistent with the `diem-infallible` philosophy.
5. THE phixum system SHALL achieve a quote update latency (market data tick to quote submission) of less than 1 millisecond at P99 under a sustained load of 1000 ticks per second in live mode, and less than 10 microseconds at P99 in sandbox/backtest mode (no network I/O on the hot path).
6. THE phixum system SHALL achieve a full portfolio Greeks recomputation latency of less than 10 milliseconds for a portfolio of 500 positions on a 4-core machine.
7. THE phixum system SHALL use `SmallVec<[T; N]>` for all per-price-level order buckets in `InMemoryMatchingCore`, with inline capacity sized to avoid heap allocation for the common case (≤4 orders per level), consistent with NautilusTrader's `INLINE_ORDERS_PER_LEVEL = 4` pattern.

### Requirement 12: Exchange Adapter Abstraction

**User Story:** As a technical lead at Keyrock, I want a clean adapter trait so that new exchanges (Bybit, OKX) can be added without modifying the core trading engine.

#### Acceptance Criteria

1. THE phixum system SHALL define an `ExchangeAdapter` trait in `phixum-network` with the following methods: `connect`, `disconnect`, `subscribe_ticker`, `subscribe_order_book`, `place_order`, `cancel_order`, `amend_order`, `get_instruments`, `get_account_summary`, `get_positions`, `get_open_orders`.
2. THE Deribit_Adapter SHALL implement `ExchangeAdapter` for Deribit, using Tokio async WebSocket (via `tokio-tungstenite`) for data and execution channels.
3. THE phixum system SHALL support running multiple `ExchangeAdapter` instances concurrently, each on its own Tokio task, with results merged into a single market data bus.
4. WHEN implementing a new exchange adapter, THE phixum system SHALL require only the implementation of the `ExchangeAdapter` trait — no changes to `phixum-strategy`, `phixum-risk`, or `phixum-execution` SHALL be required.

### Requirement 13: Configuration and Deployment

**User Story:** As a DevOps engineer at Keyrock, I want phixum to be configurable via a TOML file with environment variable overrides, packaged as a Docker image, and deployable to Kubernetes via a Helm chart.

#### Acceptance Criteria

1. THE phixum system SHALL load configuration from `config/default.toml` at startup, with any field overridable by a corresponding environment variable prefixed with `phixum_`.
2. THE phixum system SHALL validate the configuration at startup and return a structured error listing all invalid fields if validation fails, rather than panicking on first invalid field.
3. THE phixum system SHALL be packaged as a multi-stage Docker image: a `rust:1.82-slim` builder stage and a `debian:bookworm-slim` runtime stage, with the final image under 100 MB.
4. THE phixum system SHALL include a Helm chart skeleton (`helm/phixum/`) with a `Chart.yaml`, `values.yaml`, and a `Deployment` template that mounts the config as a Kubernetes `ConfigMap`.
5. THE phixum system SHALL include a GitHub Actions CI workflow (`.github/workflows/ci.yml`) that runs on every push: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --workspace`, and `cargo build --release`.

### Requirement 14: Code Quality and Mentorship Standards

**User Story:** As a technical lead at Keyrock, I want the codebase to demonstrate mentorship-grade code quality, so that it serves as a reference implementation for the Options Engineering team.

#### Acceptance Criteria

1. THE phixum system SHALL pass `cargo clippy -- -D warnings` with zero warnings on the stable Rust toolchain.
2. THE phixum system SHALL pass `cargo fmt --check` with zero formatting violations.
3. EVERY public function and type in every crate SHALL have a doc comment explaining its purpose, parameters, and any invariants.
4. EVERY design decision that deviates from the obvious approach SHALL have an inline comment citing the rationale (e.g., "// f32 hot-path: 4x faster than f64 per nautilus benchmark, <1e-4 error acceptable for quoting").
5. THE phixum system SHALL achieve at least 80% line coverage per crate as measured by `cargo-tarpaulin`.
6. THE phixum system SHALL include a `ARCHITECTURE.md` at the workspace root documenting the crate dependency graph, data flow diagram, and key design decisions with rationale.

### Requirement 15: AWS Infrastructure and Cloud Deployment

**User Story:** As a DevOps engineer at Keyrock, I want phixum deployed on AWS EKS with full infrastructure-as-code, so that the system can be provisioned, scaled, and torn down reproducibly across environments.

#### Acceptance Criteria

1. THE phixum system SHALL include Terraform modules under `infra/terraform/` for: VPC with public/private subnets, EKS cluster (managed node groups, t3.xlarge for trading nodes), RDS PostgreSQL 16 (Multi-AZ for production, single-AZ for staging), ElastiCache Redis (optional, for session state), ECR repository for the phixum Docker image, IAM roles with least-privilege policies (IRSA for EKS pod identity).
2. THE phixum system SHALL include an `infra/terraform/environments/` directory with separate `staging.tfvars` and `production.tfvars` files, allowing independent deployments per environment.
3. THE phixum system SHALL store Terraform state in an S3 backend with DynamoDB locking, configured in `infra/terraform/backend.tf`.
4. THE phixum system SHALL include a GitHub Actions workflow `.github/workflows/deploy.yml` that: builds and pushes the Docker image to ECR on merge to `main`, runs `terraform plan` on pull requests, runs `terraform apply` on merge to `main` (staging) or on manual trigger (production).
5. THE phixum system SHALL use AWS Secrets Manager for all secrets (Deribit API key/secret, database password, gRPC tokens), accessed at runtime via the AWS SDK (`aws-sdk-secretsmanager`) rather than environment variables.
6. THE phixum system SHALL include a `infra/k8s/` directory with Kubernetes manifests for: `HorizontalPodAutoscaler` (scale on CPU and custom `phixum_quote_update_latency_ns` metric), `PodDisruptionBudget` (min 1 available during rolling updates), `NetworkPolicy` (restrict ingress to gRPC port only from within cluster).
7. THE phixum system SHALL expose Prometheus metrics to AWS Managed Prometheus (AMP) via the `prometheus-remote-write` configuration, with Grafana dashboards defined as JSON in `infra/grafana/dashboards/`.

### Requirement 16: MLOps Pipeline (phixum-ml)

**User Story:** As a quant researcher at Keyrock, I want a machine learning pipeline that learns from historical fills and market data to improve spread and skew parameters over time, so that the quoting strategy continuously improves without manual tuning.

#### Acceptance Criteria

1. THE `phixum-ml` crate SHALL implement a `FeatureExtractor` that reads from the PostgreSQL `fills` and `portfolio_greeks_snapshots` tables and produces a feature matrix: per-fill features include (strike_moneyness, time_to_expiry, realised_vol_1h, dvol_at_fill, net_delta_at_fill, spread_at_fill, fill_side, pnl_1h_after_fill).
2. THE `phixum-ml` crate SHALL implement a `SpreadOptimiser` that trains a gradient-boosted regression model using pure Rust (the `lightgbm` crate via its native Rust bindings, with no Python subprocess or pyo3 dependency) to predict optimal `half_spread_vv` given the current market regime features.
3. THE `phixum-ml` crate SHALL implement a `RegimeClassifier` that classifies the current market into one of three regimes: `LowVol` (DVOL < 40), `MedVol` (40 ≤ DVOL < 80), `HighVol` (DVOL ≥ 80), and selects pre-trained spread/skew parameters per regime. The DVOL thresholds SHALL be configurable via the TOML config under `ml.regime_thresholds` (e.g., `low_vol_max = 40`, `med_vol_max = 80`) to allow tuning without recompilation.
4. THE `phixum-ml` crate SHALL implement a `ModelRegistry` that stores trained model artefacts in S3 (`s3://phixum-models/{env}/{model_name}/{version}/`), with versioning and rollback support.
5. THE `phixum-ml` crate SHALL expose a `StrategyParams` struct that the `phixum-strategy` Quote_Engine reads at startup and on a configurable refresh interval (default 1 hour), replacing the static TOML config values for `half_spread_vv`, `delta_skew_factor`, and `max_delta_skew`.
6. THE phixum system SHALL include a `phixum-research` binary crate that provides a CLI for: running backtests against historical fill data, training new models, evaluating model performance (Sharpe ratio, fill rate, average spread captured), and promoting a model version to production in the registry.
7. THE MLOps pipeline SHALL include a GitHub Actions workflow `.github/workflows/ml-train.yml` that runs on a weekly schedule: pulls the last 30 days of fills from the staging database, trains a new model, evaluates it against a holdout set, and promotes it to the registry if the Sharpe ratio improves by more than 5%.
8. THE `phixum-ml` crate SHALL implement a `ShadowMode` that runs the ML-suggested parameters in parallel with the live parameters, logging the hypothetical PnL difference to the `shadow_pnl` table in PostgreSQL, without submitting any orders — enabling safe A/B comparison before promotion.

### Requirement 17: Full Strategy Implementation

**User Story:** As an options market maker at Keyrock, I want the complete quoting strategy implemented end-to-end with all edge cases handled, so that the system can run unattended in production.

#### Acceptance Criteria

1. THE Quote_Engine SHALL implement a `VolSurfaceManager` that maintains a full implied volatility surface (strike × expiry grid) updated on every ticker tick, using cubic spline interpolation across strikes and linear interpolation across expiries. WHEN fewer than 3 strikes are available for a given expiry (insufficient points for cubic spline), THE VolSurfaceManager SHALL fall back to linear interpolation for that expiry slice.
2. THE Quote_Engine SHALL implement `DeltaHedger`: after each fill, compute the delta of the filled position and submit a spot hedge order (BTC perpetual or ETH perpetual) to bring net delta within the configured `max_delta_skew` threshold.
3. THE Quote_Engine SHALL implement `GammaScaler`: reduce quoted size by `gamma_scale_factor` when the portfolio gamma exceeds `max_gamma_threshold`, to limit convexity risk during high-volatility regimes.
4. THE Quote_Engine SHALL implement `ThetaHarvester`: widen spreads by `theta_widen_factor` when time-to-expiry is less than `theta_widen_days` (default 3 days), to compensate for accelerated theta decay risk.
5. THE Quote_Engine SHALL implement `ExpiryRollover`: automatically cancel all quotes for an expiry 30 minutes before expiration, and re-subscribe to the next available expiry.
6. THE Quote_Engine SHALL implement `CircuitBreaker`: halt all quoting for a configurable `circuit_breaker_cooldown_ms` (default 30,000) when any of the following conditions are met: DVOL moves more than 10% in 60 seconds, spot price moves more than 5% in 60 seconds, 3 or more risk rejections within any 10-second rolling window.
7. THE Quote_Engine SHALL implement `FillRateMonitor`: track the fill rate per strike (fills / quotes submitted) over a rolling 5-minute window, and widen spreads for strikes with fill rate above `max_fill_rate` (default 0.3) to avoid adverse selection.
8. THE phixum system SHALL implement a `BacktestEngine` in `phixum-research` that replays historical Deribit tick data (loaded from Parquet files via the `arrow` crate) through the full Quote_Engine logic, producing a PnL report with: total PnL, Sharpe ratio, max drawdown, fill rate, average spread captured, Greeks P&L attribution (delta PnL, gamma PnL, vega PnL, theta PnL).

### Requirement 20: In-Memory Execution Engine (Paper Trading and Backtest)

**User Story:** As a quant researcher at Keyrock, I want an in-memory execution engine that matches orders against live or historical market data without network round-trips, so that I can paper-trade and backtest strategies with realistic fill simulation at nanosecond resolution.

#### Acceptance Criteria

1. THE phixum system SHALL implement an `InMemoryMatchingCore` in `phixum-execution` using a `BTreeMap<Price, SmallVec<[RestingOrder; 4]>>` per side (bid limits, ask limits, bid stops, ask stops) for price-time priority matching, with an `AHashMap<ClientOrderId, (Side, BookKind, Price)>` index for O(1) order lookup — drawn directly from NautilusTrader's `OrderMatchingCore`.

2. THE `InMemoryMatchingCore` SHALL implement `add_order`, `delete_order`, `iterate_bids`, `iterate_asks`, and `match_order` with zero heap allocation for the common case of ≤4 orders per price level (via `SmallVec` inline storage), and SHALL support `LIMIT`, `STOP_MARKET`, `STOP_LIMIT`, and `MARKET_TO_LIMIT` order types.

3. THE phixum system SHALL implement an `InMemoryMatchingEngine` that wraps `InMemoryMatchingCore` and processes `QuoteTick`, `TradeTick`, and `OrderBookDelta` events to trigger fills, publishing `FillEvent` via the EventBus rather than through any mutex-protected state.

4. THE `InMemoryMatchingEngine` SHALL accept a pluggable `LatencyModel` trait with `get_insert_latency`, `get_update_latency`, and `get_delete_latency` methods returning `UnixNanos`, and a `StaticLatencyModel` implementation that adds a configurable `base_latency_nanos` to each operation — drawn from NautilusTrader's `StaticLatencyModel`.

5. WHEN a latency model is configured, THE `InMemoryMatchingEngine` SHALL defer order processing by placing commands in a `BinaryHeap<InflightCommand>` min-heap ordered by `(arrival_timestamp, counter)`, processing them only when the simulated clock advances past their arrival time — drawn from NautilusTrader's `SimulatedExchange` inflight queue.

6. THE phixum system SHALL implement a `SandboxExecutionClient` in `phixum-execution` that subscribes to `TickEvent` and `FillEvent` messages on the EventBus via typed handlers (closures holding `Weak` references to avoid ownership cycles), routes them to the `InMemoryMatchingEngine`, and dispatches resulting `OrderEventAny` fills through an async channel to the Order_Manager — avoiding `RefCell` re-entrancy panics on the event dispatch path.

7. THE `SandboxExecutionClient` SHALL implement the same `ExchangeAdapter` trait as the `Deribit_Adapter`, allowing the Quote_Engine and Risk_Gateway to operate identically in live, paper-trading, and backtest modes with no code changes.

8. WHEN phixum is started with `execution_mode = "sandbox"` in the TOML config, THE system SHALL use the `SandboxExecutionClient` instead of the `Deribit_Adapter`, with all other components (Quote_Engine, Risk_Gateway, Persistence_Layer, gRPC_Server) operating unchanged.

**User Story:** As a system operator at Keyrock, I want phixum to initialise its components in a defined order and shut down cleanly, so that the system never starts quoting before it is ready and never leaves orphaned orders on the exchange.

#### Acceptance Criteria

1. WHEN phixum starts, THE system SHALL execute the following initialisation sequence in order: (1) load and validate configuration, (2) connect to PostgreSQL and run pending migrations, (3) replay any records in `phixum-wal.log` and sweep `pending_fills`, (4) select execution client based on `execution_mode` config (`"live"` → `Deribit_Adapter`, `"sandbox"` → `SandboxExecutionClient`), (5) authenticate and connect the selected execution client, (6) load the instrument list and populate the instrument registry, (7) query the exchange account summary to initialise `Collateral_Resource`, (8) subscribe to ticker and DVOL channels, (9) start the gRPC server and Prometheus endpoint, (10) begin quoting. THE system SHALL not proceed to step N+1 if step N fails.
2. WHEN phixum receives SIGTERM or SIGINT, THE system SHALL execute the following shutdown sequence: (1) halt the Quote_Engine (no new quotes), (2) cancel all open orders on the exchange, (3) flush any pending fills to PostgreSQL, (4) close the Deribit WebSocket connection, (5) shut down the gRPC server, (6) exit with code 0.
3. IF cancelling open orders during shutdown fails for any instrument, THE system SHALL log a `WARN` with the instrument ID and exchange order ID, and continue the shutdown sequence rather than blocking indefinitely.

### Requirement 19: Position Reconciliation on Restart

**User Story:** As a system operator at Keyrock, I want phixum to reconcile its in-memory positions against the exchange after a restart, so that the risk gateway operates on accurate position data from the first quote.

#### Acceptance Criteria

1. WHEN phixum starts (after step 6 of the startup sequence in Requirement 18), THE Order_Manager SHALL query the Deribit `private/get_positions` endpoint for all open positions and load them into the in-memory position map.
2. THE Order_Manager SHALL compare the exchange-reported positions against the positions reconstructed from the PostgreSQL `fills` table. IF any discrepancy exceeds a configurable `reconciliation_tolerance` (default 0.001 contracts), THE system SHALL log a `WARN` with the instrument ID, exchange quantity, and database quantity, and use the exchange-reported quantity as the authoritative value.
3. THE Order_Manager SHALL query `private/get_open_orders` on startup and load any resting orders into the open orders map, so that the Quote_Engine can amend or cancel them rather than submitting duplicates.
