# Historical Backtesting Walkthrough

This tutorial demonstrates how to simulate trading strategies using deterministic historical replay with realistic slippage curves and wire latency modeling.

---

## 1. Backtest Engine Setup

```rust
use phixum_backtest::{BacktestEngine, HistoricalTick, SlippageModel, LatencyModel};
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

// 1. Initialize engine with $100k capital
let mut engine = BacktestEngine::new(100_000.0);
let instrument = InstrumentId::new("BTCUSDT".to_string());

// 2. Submit initial strategy limit order
engine.submit_order(OrderRequest::limit(instrument.clone(), OrderSide::Buy, 1.0, 65000.0, 1));

// 3. Replay historical ticks
let ticks = vec![
    HistoricalTick { instrument_id: instrument.clone(), bid: 64999.0, ask: 65000.0, timestamp_ns: 1_000_000 },
    HistoricalTick { instrument_id: instrument.clone(), bid: 65050.0, ask: 65051.0, timestamp_ns: 2_000_000 },
];

let result = engine.run(ticks);
println!("Final Equity: ${:.2}, PnL: ${:+.2}", result.final_equity, result.total_pnl);
```
