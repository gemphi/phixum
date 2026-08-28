# PHIXUM Documentation Hub

Welcome to the comprehensive technical documentation for **PHIXUM** — the ultra-low-latency cryptocurrency options market-making, derivatives execution, and high-frequency backtesting engine written in Rust, architected on the [NautilusTrader](https://nautilustrader.io) event-driven paradigm.

---

## 1. System Architecture Map

```text
                    ┌─────────┐
                    │ Layer 16│  Application & CLI
                    └────┬────┘
                         ▼
              ┌────────────────────┐
              │      Layer 15      │  Quantitative Strategies
              └─────────┬──────────┘
                        ▼
         ┌──────────────────────────────────┐
         │            Layer 14              │  Execution & Algo Orders
         └──────────────────┬───────────────┘
                            ▼
    ┌──────────────────────────────────────────────────┐
    │                     Layer 13                     │  Risk & Collateral
    │                     Layer 12                     │  Pricing & Vol Surface
    │                     Layer 11                     │  ML & Calibration
    └──────────────────────┬───────────────────────────┘
                           ▼
    ┌──────────────────────────────────────────────────┐
    │                     Layer 10                     │  Portfolio & Margin
    │                     Layer 09                     │  Risk Analytics
    │                     Layer 08                     │  Backtesting
    │                     Layer 07                     │  Indicators & Signals
    └──────────────────────┬───────────────────────────┘
                           ▼
    ┌──────────────────────────────────────────────────┐
    │                     Layer 06                     │  Exchange Adapters
    │                     Layer 05                     │  Network Transport
    │                     Layer 04                     │  Market Data & Order Book
    │                     Layer 03                     │  Persistence & WAL
    │                     Layer 02                     │  Event Bus & Ring Buffers
    └──────────────────────┬───────────────────────────┘
                           ▼
         ┌──────────────────────────────────┐
         │            Layer 01              │  Core Domain Model
         └──────────────────────────────────┘
```

---

## 2. Documentation Sections

### 🧠 Concepts ([`concepts/`](concepts/index.md))
- [Architecture & Concurrency](concepts/architecture.md)
- [Linear Collateral & Diem Move Model](concepts/move_collateral.md)
- [Black-Scholes & Greeks Analytics](concepts/greeks.md)
- [Multi-Venue Exchange Adapters](concepts/adapters.md)
- [L2/L3 Order Book Maintenance](concepts/order_book.md)
- [Historical Simulation & Backtesting](concepts/backtesting.md)
- [Portfolio Ledger & Margining](concepts/portfolio.md)
- [Algorithmic Slicing & Execution](concepts/execution.md)
- [Account Bookkeeping & PnL](concepts/accounting.md)
- [Actor Model & Component Lifecycles](concepts/actors.md)
- [Market Data & Bar Aggregators](concepts/data.md)
- [Orders & Contingency Instructions](concepts/orders.md)
- [Pre-Trade Risk & Limit Controls](concepts/risk.md)
- [Trading Strategies & Signal Engines](concepts/strategies.md)

### 🔌 Integrations ([`integrations/`](integrations/index.md))
- [Binance (Spot, Futures, Options)](integrations/binance.md)
- [Bybit (Unified Account)](integrations/bybit.md)
- [OKX (v5 Unified API)](integrations/okx.md)
- [Hyperliquid (L1/L2 On-Chain DEX)](integrations/hyperliquid.md)
- [Coinbase (Advanced Trade)](integrations/coinbase.md)
- [Kraken (Futures & Spot)](integrations/kraken.md)
- [BitMEX (XBT Swaps & Futures)](integrations/bitmex.md)
- [Interactive Brokers (TWS Socket)](integrations/ibkr.md)
- [Polymarket (Prediction Markets)](integrations/polymarket.md)
- [Deribit (Options & Perps)](integrations/deribit.md)

### 🛠️ Developer Guide ([`developer_guide/`](developer_guide/index.md))
- [Writing Strategies & Signal Engines](developer_guide/writing_strategies.md)
- [Custom Volatility & Technical Indicators](developer_guide/custom_indicators.md)
- [Benchmarking & Latency Profiling](developer_guide/benchmarks.md)

### 🎓 Tutorials ([`tutorials/`](tutorials/index.md))
- [Quick Start Guide](tutorials/quickstart.md)
- [Building a Delta-Neutral Market Maker](tutorials/delta_neutral_quoter.md)
- [Historical Backtesting Walkthrough](tutorials/backtesting_tutorial.md)
