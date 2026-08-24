# Market Data Types, Multi-Resolution Bar Aggregators & Data Catalogs

PHIXUM ingests, normalizes, and aggregates high-frequency market data streams into strongly-typed domain events with sub-nanosecond timestamp precision.

---

## 1. Core Domain Market Data Types

```
       +-------------------------------------------------------+
       |             Ingress Market Data Protocol              |
       +-------------------------------------------------------+
                                  │
         +------------------------+------------------------+
         |                        |                        |
         ▼                        ▼                        ▼
  +--------------+         +--------------+         +--------------+
  | MarketDataTick|        | OrderBookDepth|        |  OHLCV Bar   |
  | • Last Price |         | • L2 25 Levels|        | • Time/Tick  |
  | • Bid & Ask  |         | • Sorted BTree|        | • Volume/Runs|
  | • Nano Ts    |         | • Micro-Price |        | • Sub-Nanos  |
  +--------------+         +--------------+         +--------------+
```

---

## 2. Multi-Resolution Bar Aggregator Engine

`BarAggregator` converts raw trade ticks into structured OHLCV bars based on three trigger modes:

```
              [ Streaming Raw Trades / Ticks ]
                             │
                             ▼
               +---------------------------+
               |   Check Threshold Trigger |
               +---------------------------+
                             │
         +-------------------+-------------------+
         |                   |                   |
   [ Time Elapsed ]    [ Tick Count Hit ]  [ Volume Target ]
   (e.g., 1m / 1h)     (e.g., 1000 ticks)  (e.g., 50 BTC)
         |                   |                   |
         +-------------------+-------------------+
                             │
                             ▼
               +---------------------------+
               |   Seal Completed Bar      |
               |   Open | High | Low       |
               |   Close | Volume | Time   |
               +---------------------------+
```

---

## 3. Rust Code Usage

```rust
use phixum_data::{BarAggregator, BarType};

// 1. Initialize a 100-tick bar aggregator
let mut agg = BarAggregator::new(BarType::Tick { count: 100 });

// 2. Stream individual ticks into the aggregator
for i in 0..250 {
    let price = 65000.0 + (i as f64) * 2.0;
    let ts_ns = (i as u64) * 100_000_000;
    if let Some(bar) = agg.add_tick(price, 0.5, ts_ns) {
        println!("Completed Bar: Open ${:.1} | High ${:.1} | Low ${:.1} | Close ${:.1} | Vol {:.1}",
            bar.open, bar.high, bar.low, bar.close, bar.volume);
    }
}
```
