# Historical Backtesting & Simulation Engine

`phixum-backtest` provides a deterministic, event-driven backtesting environment equipped with realistic non-linear slippage models, latency delay queues, and complete portfolio equity accounting.

---

## 1. Research-to-Live Parity Principle

In standard quantitative trading frameworks, backtesting is conducted via vectorized pandas operations in Python, while live execution is rewritten in C++/Rust. This causes **execution divergence** — strategies that look profitable in simulation fail in production due to unmodeled order queue dynamics, network latency, and market impact.

PHIXUM guarantees **100% research-to-live parity**:
- The exact same Rust `Strategy` trait runs in both backtesting and live trading.
- The `Clock` abstraction allows the exact same trading logic to run against historical nanosecond timestamps without changing a single line of code.

```
       +-------------------------------------------------------+
       |             Historical Tick Catalog (L2 Depth)        |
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

### A. Non-Linear Slippage & Market Impact Model
Computes realistic fill execution prices by penalizing order size relative to available top-of-book depth:

$$P_{\text{exec}} = \begin{cases} P_{\text{ask}} \cdot \left(1 + \text{BaseBps} + \gamma \cdot \left(\frac{Q_{\text{order}}}{Q_{\text{book}}}\right)^2\right) & \text{for Buy Orders} \\ P_{\text{bid}} \cdot \left(1 - \text{BaseBps} - \gamma \cdot \left(\frac{Q_{\text{order}}}{Q_{\text{book}}}\right)^2\right) & \text{for Sell Orders} \end{cases}$$

### B. Discrete Latency Queue Modeling
Models wide-area network propagation and exchange matching engine delays:

$$t_{\text{execution}} = t_{\text{dispatch}} + \Delta t_{\text{wire}} + \Delta t_{\text{engine}}$$

Orders resting in the simulated book fill only when subsequent market ticks satisfy the limit price criteria after the arrival timestamp.

---

## 3. Complete Rust Backtesting Example

```rust
use phixum_backtest::{BacktestEngine, HistoricalTick};
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

// 1. Initialize engine with $100,000 USD initial capital
let mut engine = BacktestEngine::new(100_000.0);
let instrument = InstrumentId::new("BTCUSDT".to_string());

// 2. Submit initial strategy limit order
engine.submit_order(OrderRequest::limit(instrument.clone(), OrderSide::Buy, 1.0, 65000.0, 1));

// 3. Replay historical ticks
let ticks = vec![
    HistoricalTick { instrument_id: instrument.clone(), bid: 64995.0, ask: 65000.0, timestamp_ns: 1_000_000_000 },
    HistoricalTick { instrument_id: instrument.clone(), bid: 65050.0, ask: 65055.0, timestamp_ns: 2_000_000_000 },
];

let summary = engine.run(ticks);
println!("Initial Cash: ${:.2}", summary.initial_cash);
println!("Final Equity: ${:.2}", summary.final_equity);
println!("Net PnL     : ${:+.2}", summary.total_pnl);
println!("Fills Count : {}", summary.fills_count);
```
