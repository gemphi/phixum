# `phixum-data`

High-performance L2/L3 order book depth builder and multi-resolution bar aggregators.

---

## Overview

`phixum-data` provides market data structures for processing streaming exchange depth and generating consolidated OHLCV bars for quantitative strategy execution.

```
       +---------------------------------------------+
       |             Exchange Ticks / Depth          |
       +---------------------------------------------+
                              │
              +---------------+---------------+
              │                               │
              ▼                               ▼
  +-----------------------+       +-----------------------+
  |    OrderBookL2 Depth  |       |   BarAggregator Engine|
  |  • BTreeMap Sorted    |       |  • Time Bars (1s, 1m) |
  |  • Top-of-Book BBO    |       |  • Tick Bars (1000)   |
  |  • Spread & Mid-Price |       |  • Volume Bars (50 BTC|
  +-----------------------+       +-----------------------+
              │                               │
              +---------------+---------------+
                              │
                              ▼
       +---------------------------------------------+
       |         Quantitative Strategy Engine        |
       +---------------------------------------------+
```

---

## Technical Features

* **`OrderBookL2`**: Sorted B-Tree based limit order book maintaining discrete price levels with O(log N) updates, top-of-book BBO retrieval, and configurable depth slice extractions.
* **`BarAggregator`**: Stateful bar aggregator supporting time intervals, fixed tick counts, and cumulative volume thresholds with sub-nanosecond timestamp indexing.

---

## Module Organization

```
phixum-data
├── Cargo.toml
├── README.md
├── FLOW.md
└── src
    ├── lib.rs              # Exports and integration tests
    ├── orderbook.rs        # L2 Order book and BBO structs
    └── bar_aggregator.rs   # Multi-resolution OHLCV bar builder
```
