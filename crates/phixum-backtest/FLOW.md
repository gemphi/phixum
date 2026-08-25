# `phixum-backtest` — Historical Event Replay & Matching Simulation Flow (`FLOW.md`)

This document details the deterministic clock stepping, latency delay queues, non-linear slippage models, and equity curve attribution within `phixum-backtest`.

---

## 1. Historical Event Replay Execution Pipeline

```
           [ Historical Tick Buffer / Catalog (L2 Depth & Trades) ]
                                      │
                                      │  1. Dispatch Next Event
                                      ▼
           +------------------------------------------------------+
           | Step 1: Step Deterministic TestClock                 |
           | • TestClock::set_time(event.timestamp_ns)            |
           | • Zero thread sleep / zero race conditions           |
           +------------------------------------------------------+
                                      │
                                      │  2. on_tick(tick)
                                      ▼
           +------------------------------------------------------+
           | Step 2: Strategy Indicator & Signal Evaluation       |
           | • Update fast & slow moving averages                 |
           | • Evaluate entry/exit conditions                     |
           | • Construct OrderRequest                             |
           +------------------------------------------------------+
                                      │
                                      │  3. submit_order(OrderRequest)
                                      ▼
           +------------------------------------------------------+
           | Step 3: MatchingSim Matching Core Simulation         |
           | • Apply Latency Delay (e.g. +5ms simulated wire time)|
           | • Evaluate SlippageModel (Base bps + quadratic size) |
           | • Match against prevailing Bid / Ask Depth           |
           +------------------------------------------------------+
                                      │
                                      │  4. Emit FillEvent
                                      ▼
           +------------------------------------------------------+
           | Step 4: Portfolio Bookkeeping & Performance          |
           | • Update cash balance and position cost basis        |
           | • Append point to Equity Curve                       |
           | • Track High-Water Mark and Peak Drawdown            |
           +------------------------------------------------------+
```
