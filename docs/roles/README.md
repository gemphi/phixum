# Phixum System Roles

This directory details the **16 neutral system roles** enabled by the **Phixum** platform, architected on the [NautilusTrader](https://nautilustrader.io) event-driven paradigm.

---

## 1. 16-Layer Ascending Role Tree

```text
                    ┌───────────┐
                    │  Layer 16 │  Application & CLI ◄── [16. Node Orchestrator]
                    └─────┬─────┘
                          ▼
              ┌────────────────────┐
              │     Layer 15       │  Strategies ◄── [01. Market Maker]
              └─────────┬──────────┘
                        ▼
         ┌──────────────────────────────────┐
         │            Layer 14              │  Execution ◄── [04. Algo Trader]
         └──────────────────┬───────────────┘
                            ▼
    ┌──────────────────────────────────────────────────┐
    │                     Layer 13                     │  Risk ◄── [05. Risk Officer]
    │                     Layer 12                     │  Pricing ◄── [02. Vol Arbitrageur]
    │                     Layer 11                     │  ML ◄── [06. Quant Researcher]
    └──────────────────────┬───────────────────────────┘
                           ▼
    ┌──────────────────────────────────────────────────┐
    │                     Layer 10                     │  Portfolio ◄── [07. Portfolio Manager]
    │                     Layer 09                     │  Analytics ◄── [03. Delta Hedger]
    │                     Layer 08                     │  Backtest ◄── [11. Structurer]
    │                     Layer 07                     │  Indicators ◄── [13. Cross-Venue Arb]
    └──────────────────────┬───────────────────────────┘
                           ▼
    ┌──────────────────────────────────────────────────┐
    │                     Layer 06                     │  Adapters ◄── [09. Connectivity]
    │                     Layer 05                     │  Network ◄── [08. Latency Engineer]
    │                     Layer 04                     │  Market Data ◄── [12. Data Engineer]
    │                     Layer 03                     │  Persistence ◄── [10. Clearing]
    │                     Layer 02                     │  Event Bus ◄── [15. Systems Architect]
    └──────────────────────┬───────────────────────────┘
                           ▼
         ┌──────────────────────────────────┐
         │            Layer 01              │  Core Model ◄── [14. Compliance]
         └──────────────────────────────────┘
```

---

## 2. 16 Roles Matrix & Core Responsibilities

| Role ID | Role Title | Primary Phixum Crate | Key Focus Area | Key Architectural Proof |
| :--- | :--- | :--- | :--- | :--- |
| **01** | [`Options Market Maker`](./01_options_market_maker.md) | `phixum-strategy` | Two-Sided Quoting, Vol Skew, Auto-Hedging | `QuoteEngine`, dynamic bid/ask spreads |
| **02** | [`Volatility Arbitrageur`](./02_volatility_arbitrageur.md) | `phixum-pricing` | Arbitrage-Free Surfaces, Butterfly Spreads | `ArbitrageValidator`, Breeden-Litzenberger density |
| **03** | [`Delta-Neutral Hedger`](./03_delta_neutral_hedger.md) | `phixum-strategy` | Gamma Scalping, Band-Based Rebalancing | `DeltaHedger`, automated boundary rebalancing |
| **04** | [`Execution Algo Trader`](./04_execution_algo_trader.md) | `phixum-trading` / `phixum-execution` | TWAP, VWAP, Iceberg Slicing, Sniping | `TwapExecutor`, `IcebergExecutor`, `MatchingEngine` |
| **05** | [`Chief Risk Officer`](./05_chief_risk_officer.md) | `phixum-risk` | VaR, Expected Shortfall, Linear Collateral | `RiskGateway`, `CollateralPool`, `RiskLimits` |
| **06** | [`Quantitative Researcher`](./06_quantitative_researcher.md) | `phixum-ml` / `phixum-pricing` | Autodiff Greeks, Manifold Calibration | Dual-number autodiff, surface tensor manifolds |
| **07** | [`Portfolio Manager`](./07_portfolio_manager.md) | `phixum-portfolio` | Multi-Asset Margin, Drawdown Control | Cross-margin capital allocations, `PositionTracker` |
| **08** | [`Latency & Network Engineer`](./08_latency_engineer.md) | `phixum-network` | Zero-Lock Concurrency, Ring Buffers | Lock-free priority queues, sub-microsecond event bus |
| **09** | [`Exchange Connectivity Specialist`](./09_exchange_connectivity.md) | `phixum-deribit` / `phixum-adapters` | WebSocket / REST / FIX Protocols | Non-blocking Deribit client, order serialization |
| **10** | [`Clearing & Settlement Officer`](./10_clearing_settlement.md) | `phixum-persistence` | WAL Buffering, Snapshot Replay | Three-phase write-ahead logging, state recovery |
| **11** | [`Structured Products Structurer`](./11_structured_products.md) | `phixum-backtest` | Exotic Payoffs, Dispersion Strategies | Deterministic historical tick simulation |
| **12** | [`Market Data Infra Engineer`](./12_market_data_engineer.md) | `phixum-data` | L2/L3 Order Book Maintenance | Fast BTreeMap depth reconstruction, tick streaming |
| **13** | [`Cross-Venue Arbitrageur`](./13_cross_venue_arbitrageur.md) | `phixum-indicators` | Basis Trading, Funding Rate Arbitrage | Real-time basis trackers, moving average spreads |
| **14** | [`Compliance & Surveillance Lead`](./14_compliance_surveillance.md) | `phixum-model` | Spoofing Guards, Wash Trading Prevention | Invariant assertions, typestate validation |
| **15** | [`Distributed Systems Architect`](./15_distributed_systems_architect.md) | `phixum-strategy` / `phixum-core` | Rayon Block-STM Parallelization | Multi-threaded Greeks reduction, thread safety |
| **16** | [`Trading Desk Tech Lead`](./16_trading_desk_tech_lead.md) | `phixum-node` | Runtime Orchestration, Config Validation | Infallible config parser, supervisor lifecycle |
