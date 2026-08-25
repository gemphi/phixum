# `phixum-examples` — Complete Nautilus Trader-Style Trading & Quantitative Examples

`phixum-examples` provides a suite of 14 production-ready, executable example binaries mirroring the design patterns and trading algorithms of **Nautilus Trader**.

---

## 1. Architectural Mission & Overview

`phixum-examples` demonstrates how the 22 PHIXUM crates compose into trading bots, backtest harnesses, options market makers, and real-time risk monitors.

```
       +-------------------------------------------------------+
       |             phixum-examples Master Suite              |
       +-------------------------------------------------------+
                                  │
         +------------------------+------------------------+
         |                        |                        |
         ▼                        ▼                        ▼
  +--------------+         +--------------+         +--------------+
  |  Data & Time |         |  Indicators  |         |  Strategies  |
  |  • Load Bars |         |  • EMA & BB  |         |  • EMA Cross |
  |  • Bar Agg   |         |  • Cascading |         |  • FX Maker  |
  |  • Clock Step|         |  • Imbalance |         |  • Grid MM   |
  +--------------+         +--------------+         +--------------+
         │                        │                        │
         +------------------------+------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |              Derivatives & Tail Risk Models           |
       |  • Options Delta Neutral Hedger                       |
       |  • Hyperliquid TWAP Slicer & DEX Router               |
       |  • Polymarket Prediction Quoter                       |
       |  • 95% & 99% VaR / Expected Shortfall                 |
       +-------------------------------------------------------+
```

---

## 2. Catalog of Executable Examples

| Binary Name | Description | Source File |
| :--- | :--- | :--- |
| `example_01_load_bars` | Load & iterate historical OHLCV bar catalogs | [`src/bin/example_01_load_bars.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_01_load_bars.rs) |
| `example_02_clock_timer` | Deterministic `TestClock` time stepping | [`src/bin/example_02_clock_timer.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_02_clock_timer.rs) |
| `example_03_bar_aggregation` | Stateful time, tick, and volume bar aggregation | [`src/bin/example_03_bar_aggregation.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_03_bar_aggregation.rs) |
| `example_04_using_portfolio` | Cash ledger balance, side flips, and margin | [`src/bin/example_04_using_portfolio.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_04_using_portfolio.rs) |
| `example_05_using_indicators` | Real-time EMA, Bollinger Bands, and RSI | [`src/bin/example_05_using_indicators.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_05_using_indicators.rs) |
| `example_06_cascaded_indicators`| Multi-stage cascaded indicator pipelines | [`src/bin/example_06_cascaded_indicators.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_06_cascaded_indicators.rs) |
| `example_07_orderbook_imbalance`| L2 Order Book Imbalance (OBI) & micro-price | [`src/bin/example_07_orderbook_imbalance.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_07_orderbook_imbalance.rs) |
| `example_08_crypto_ema_cross` | Full historical tick crossover backtest | [`src/bin/example_08_crypto_ema_cross.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_08_crypto_ema_cross.rs) |
| `example_09_fx_market_maker` | Continuous FX two-sided market making | [`src/bin/example_09_fx_market_maker.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_09_fx_market_maker.rs) |
| `example_10_options_delta_hedge`| Multi-strike Black-Scholes delta neutral hedge | [`src/bin/example_10_options_delta_hedge.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_10_options_delta_hedge.rs) |
| `example_11_hyperliquid_twap` | High-frequency DEX TWAP order slicing | [`src/bin/example_11_hyperliquid_twap.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_11_hyperliquid_twap.rs) |
| `example_12_polymarket_quoter`| Prediction market YES/NO token maker | [`src/bin/example_12_polymarket_quoter.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_12_polymarket_quoter.rs) |
| `example_13_var_tail_risk` | 95% & 99% historical VaR / Expected Shortfall | [`src/bin/example_13_var_tail_risk.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_13_var_tail_risk.rs) |
| `example_14_bitmex_grid_market_maker`| Multi-level perpetual grid order quoter | [`src/bin/example_14_bitmex_grid_market_maker.rs`](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-examples/src/bin/example_14_bitmex_grid_market_maker.rs) |

---

## 3. How to Run Any Example

Execute any example binary directly with Cargo:

```bash
cargo run -p phixum-examples --bin example_01_load_bars
cargo run -p phixum-examples --bin example_08_crypto_ema_cross
cargo run -p phixum-examples --bin example_10_options_delta_hedge
cargo run -p phixum-examples --bin example_11_hyperliquid_twap
```
