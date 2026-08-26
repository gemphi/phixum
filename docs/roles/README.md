# Phixum Institutional Engineering & Trading Roles

This directory details the **16 core quantitative, engineering, and trading roles** enabled by the **Phixum Modular Options Engine** (architected on the NautilusTrader high-performance event-driven paradigm).

---

## 1. 16-Layer Architectural Hierarchy & Role Mapping

```text
                                  ┌───────────────────────────────┐
                                  │   Layer 16: Application & CLI │ ◄── [16. Trading Desk Tech Lead]
                                  └───────────────┬───────────────┘
                                                  ▼
                               ┌─────────────────────────────────────┐
                               │ Layer 15: Quantitative Strategies   │ ◄── [01. Options Market Maker]
                               └──────────────────┬──────────────────┘
                                                  ▼
                         ┌─────────────────────────────────────────────────┐
                         │   Layer 14: Execution & Algorithmic Orders      │ ◄── [04. Execution Algo Trader]
                         └────────────────────────┬────────────────────────┘
                                                  ▼
                    ┌───────────────────────────────────────────────────────────┐
                    │       Layer 13: Real-Time Risk & Collateral Pools         │ ◄── [05. Chief Risk Officer]
                    └─────────────────────────────┬─────────────────────────────┘
                                                  ▼
               ┌─────────────────────────────────────────────────────────────────────┐
               │         Layer 12: Options Pricing, Vol Surface & Block Greeks       │ ◄── [02. Volatility Arbitrageur]
               └──────────────────────────────────┬──────────────────────────────────┘
                                                  ▼
          ┌───────────────────────────────────────────────────────────────────────────────┐
          │               Layer 11: Machine Learning & Adaptive Calibration               │ ◄── [06. Quantitative Researcher]
          └───────────────────────────────────────┬───────────────────────────────────────┘
                                                  ▼
     ┌─────────────────────────────────────────────────────────────────────────────────────────┐
     │                     Layer 10: Portfolio Management & Margin Engine                      │ ◄── [07. Portfolio Manager]
     └────────────────────────────────────────────┬────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                           Layer 09: Quantitative Risk & Performance Analytics                     │ ◄── [03. Delta-Neutral Hedger]
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 08: Event-Driven Backtesting & Historical Simulation                  │ ◄── [11. Structured Products Structurer]
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 07: Statistical Indicators & Signal Generators                        │ ◄── [13. Cross-Venue Arbitrageur]
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 06: Exchange Adapters & Protocol Drivers (Deribit, etc.)                  │ ◄── [09. Exchange Connectivity Specialist]
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 05: High-Performance gRPC & WebSocket Transport                       │ ◄── [08. Latency & Network Engineer]
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 04: Market Data Pipeline & L2/L3 Order Book Engine                    │ ◄── [12. Market Data Infra Engineer]
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 03: Write-Ahead Log (WAL) Persistence & Deterministic Replay              │ ◄── [10. Clearing & Settlement Officer]
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 02: Zero-Lock Event Bus & Priority Ring-Buffer Network                    │ ◄── [15. Distributed Systems Architect]
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 01: Core Domain Model, Types & Memory Foundations                         │ ◄── [14. Compliance & Surveillance Lead]
└───────────────────────────────────────────────────────────────────────────────────────────────────┘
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
