# Institutional Engineering & Trading Roles (`JOB.MD`)

**Phixum** is designed to satisfy the rigorous technical requirements of quantitative trading institutions, hedge funds, and market making firms across **16 specialized engineering and trading roles**.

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

## 2. Detailed Role Specifications

Detailed specifications for each role are documented in the [`roles/`](./roles/) directory:

1. [**Options Market Maker**](./roles/01_options_market_maker.md): Automated quoting, inventory skew management, and spread capture (`phixum-strategy`).
2. [**Volatility Arbitrageur**](./roles/02_volatility_arbitrageur.md): Breeden-Litzenberger arbitrage-free surface validation (`phixum-pricing`).
3. [**Delta-Neutral Hedger**](./roles/03_delta_neutral_hedger.md): Dynamic gamma scalping and asymptotic band hedging (`phixum-strategy`).
4. [**Execution Algo Trader**](./roles/04_execution_algo_trader.md): TWAP, VWAP, Iceberg, and sniper execution algorithms (`phixum-trading`, `phixum-execution`).
5. [**Chief Risk Officer**](./roles/05_chief_risk_officer.md): Non-parametric VaR, Expected Shortfall, and linear collateral protection (`phixum-risk`, `phixum-analysis`).
6. [**Quantitative Researcher**](./roles/06_quantitative_researcher.md): Dual-number forward-mode autodiff and manifold calibration (`phixum-pricing`, `phixum-ml`).
7. [**Portfolio Manager**](./roles/07_portfolio_manager.md): Multi-asset margin, capital efficiency, and peak-to-trough drawdown controls (`phixum-portfolio`, `phixum-analysis`).
8. [**Latency & Network Engineer**](./roles/08_latency_engineer.md): Zero-lock event bus, lock-free ring buffers, and sub-microsecond transit (`phixum-network`).
9. [**Exchange Connectivity Specialist**](./roles/09_exchange_connectivity.md): Resilient WebSocket/REST gateway adapters for Deribit, OKX, and Binance (`phixum-adapters`, `phixum-deribit`).
10. [**Clearing & Settlement Officer**](./roles/10_clearing_settlement.md): Write-ahead log (WAL) persistence, three-phase commits, and deterministic replay (`phixum-persistence`).
11. [**Structured Products Structurer**](./roles/11_structured_products.md): Exotic option payoffs, barrier payoffs, and correlation dispersion trades (`phixum-backtest`, `phixum-pricing`).
12. [**Market Data Infra Engineer**](./roles/12_market_data_engineer.md): Real-time L2/L3 order book reconstruction and tick aggregation feeds (`phixum-data`).
13. [**Cross-Venue Arbitrageur**](./roles/13_cross_venue_arbitrageur.md): Cash-and-carry basis and perpetual funding rate arbitrage (`phixum-indicators`, `phixum-strategy`).
14. [**Compliance & Surveillance Lead**](./roles/14_compliance_surveillance.md): Pre-trade spoofing guards, wash-trade prevention, and immutable auditing (`phixum-model`, `phixum-risk`).
15. [**Distributed Systems Architect**](./roles/15_distributed_systems_architect.md): Block-STM parallel scheduling and multi-core Rayon reduction (`phixum-strategy`, `phixum-core`).
16. [**Trading Desk Tech Lead**](./roles/16_trading_desk_tech_lead.md): End-to-end node orchestration, configuration verification, and production reliability (`phixum-node`).
