# `phixum-backtest` — Event-Driven Historical Simulation & Matching Engine

`phixum-backtest` provides a deterministic historical simulation harness with realistic market impact, non-linear slippage models, latency delay queues, and full portfolio equity accounting.

---

## 1. Architectural Mission & Invariant Guarantees

Backtest overfitting and execution optimism (assuming limit orders fill at exact mid-prices without delay) are the leading causes of live trading failure. `phixum-backtest` simulates order book queue priority, venue latency, and market impact to produce realistic historical performance estimates.

```
       +-------------------------------------------------------+
       |             Historical Tick / L2 Depth Catalog        |
       +-------------------------------------------------------+
                                  │
                                  │  1. Dispatch Tick & Step TestClock
                                  ▼
       +-------------------------------------------------------+
       |             User Strategy Instance                    |
       |  • Evaluate Streaming Indicators                      |
       |  • Generate OrderRequest                              |
       +-------------------------------------------------------+
                                  │
                                  │  2. Submit OrderRequest
                                  ▼
       +-------------------------------------------------------+
       |             MatchingSim Simulator Core                |
       |  • Latency Delay Queue (e.g. 5ms wire latency)        |
       |  • SlippageModel (Quadratic Market Impact)            |
       |  • Order Book Queue Priority Simulation               |
       +-------------------------------------------------------+
                                  │
                                  │  3. Emit FillEvent
                                  ▼
       +-------------------------------------------------------+
       |             Portfolio Ledger & Equity Curve           |
       |  • Update Cash Balance & Position Bookkeeping         |
       |  • High-Water Mark & Max Drawdown Recording           |
       +-------------------------------------------------------+
```

---

## 2. Quantitative Simulation Models

### A. Realistic Slippage & Market Impact Model
Computes executed fill prices by penalizing order size relative to available top-of-book depth:

$$P_{\text{exec}} = P_{\text{market}} \cdot \left(1 \pm \text{BaseSlippageBps} \pm \gamma \cdot \left(\frac{Q_{\text{order}}}{Q_{\text{available}}}\right)^2\right)$$

### B. Discrete Latency Delay Queue
Every simulated message (order submit, cancel, fill) is assigned a realistic round-trip wire latency:

$$t_{\text{arrive}} = t_{\text{dispatch}} + \Delta t_{\text{wire}} + \Delta t_{\text{matching}}$$

### C. Matching Simulation Logic
- **Market Orders**: Cross the prevailing Best Bid (Sell) or Best Ask (Buy) immediately with slippage penalty.
- **Limit Orders**: Rest in the simulated book and only fill when the simulated market price crosses through the limit price.

---

## 3. Rust API Reference & Code Usage

```rust
use phixum_backtest::{BacktestEngine, LatencyModel, SlippageModel};
use phixum_model::MarketDataTick;

// 1. Initialize backtest engine with $100k cash and 5ms simulated latency
let slippage = SlippageModel::quadratic(2.0, 0.05); // 2 bps base + quadratic impact
let latency = LatencyModel::fixed_nanos(5_000_000);   // 5ms
let mut engine = BacktestEngine::new(100_000.0, slippage, latency);

// 2. Replay historical ticks
let tick = MarketDataTick::new("BTCUSDT", 65000.0, 64995.0, 65005.0, 10.0, 1000);
engine.process_tick(&tick);

// 3. Inspect final backtest performance
let summary = engine.portfolio_summary();
println!("Final Equity: ${:.2}, PnL: ${:.2}", summary.equity, summary.pnl);
```

---

## 4. Module Organization

```
phixum-backtest
├── Cargo.toml
├── README.md
├── FLOW.md
└── src
    ├── lib.rs              # Backtest exports and test suite
    ├── engine.rs           # Event-driven BacktestEngine harness
    └── matching_sim.rs     # Matching simulator, slippage, and latency models
```
