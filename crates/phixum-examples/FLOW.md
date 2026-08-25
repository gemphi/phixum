# `phixum-examples` — Execution Pipeline & Data Flow (`FLOW.md`)

This document details the data lifecycle and execution flow across the 14 quantitative examples in `phixum-examples`.

---

## 1. End-to-End Quantitative Trading Lifecycle Flow

```
   [ Ingress: CSV Bars / Streaming Ticks / L2 Order Book ]
                              │
                              ▼
   +------------------------------------------------------+
   | Step 1: Ingestion & Time Stepping                    |
   | • example_01_load_bars: Load historical data         |
   | • example_02_clock_timer: Step TestClock             |
   | • example_03_bar_aggregation: Aggregate into Bars    |
   +------------------------------------------------------+
                              │
                              ▼
   +------------------------------------------------------+
   | Step 2: Streaming Quantitative Signals               |
   | • example_05_using_indicators: Compute EMA, BB, RSI  |
   | • example_06_cascaded_indicators: Multi-Stage Signal |
   | • example_07_orderbook_imbalance: Compute OBI / VWAP |
   +------------------------------------------------------+
                              │
                              ▼
   +------------------------------------------------------+
   | Step 3: Strategy & Derivatives Quoting               |
   | • example_08_crypto_ema_cross: Backtest Tick Signals |
   | • example_09_fx_market_maker: Continuous FX Quotes   |
   | • example_10_options_delta_hedge: Black-Scholes Greeks|
   | • example_12_polymarket_quoter: CTF Probability Spreads|
   | • example_14_bitmex_grid_market_maker: Multi-Level Grid|
   +------------------------------------------------------+
                              │
                              ▼
   +------------------------------------------------------+
   | Step 4: Algorithmic Execution Slicing                |
   | • example_11_hyperliquid_twap: Slice into Child Orders|
   +------------------------------------------------------+
                              │
                              ▼
   +------------------------------------------------------+
   | Step 5: Ledger Accounting & Risk Attribution         |
   | • example_04_using_portfolio: Position Side Flips    |
   | • example_13_var_tail_risk: 95%/99% VaR & CVaR       |
   +------------------------------------------------------+
```
