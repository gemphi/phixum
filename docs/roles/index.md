# Phixum System Roles

The Phixum platform defines **16 neutral system roles** — each mapping to a layer in the 16-layer architecture tree. These roles are framework-level responsibilities, not job titles.

---

## Ascending Role Tree

```text
                              ┌───────────┐
                              │  Role 16  │  Application Orchestration
                              └─────┬─────┘
                                    ▼
                          ┌───────────────────┐
                          │     Role 15       │  Strategy Engine
                          └─────────┬─────────┘
                                    ▼
                    ┌───────────────────────────────┐
                    │          Role 14              │  Execution & Slicing
                    └──────────────┬────────────────┘
                                   ▼
              ┌──────────────────────────────────────────┐
              │                 Role 13                  │  Risk & Collateral
              └────────────────────┬─────────────────────┘
                                   ▼
        ┌──────────────────────────────────────────────────────┐
        │                     Role 12                          │  Pricing & Vol Surface
        └──────────────────────────┬───────────────────────────┘
                                   ▼
    ┌──────────────────────────────────────────────────────────────┐
    │                         Role 11                              │  ML & Calibration
    └──────────────────────────────┬───────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                              Role 10                                 │  Portfolio & Margin
└──────────────────────────────────┬───────────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                              Role 09                                 │  Risk Analytics
└──────────────────────────────────┬───────────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                              Role 08                                 │  Backtesting
└──────────────────────────────────┬───────────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                              Role 07                                 │  Indicators & Signals
└──────────────────────────────────┬───────────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                              Role 06                                 │  Exchange Adapters
└──────────────────────────────────┬───────────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                              Role 05                                 │  Network Transport
└──────────────────────────────────┬───────────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                              Role 04                                 │  Market Data & Order Book
└──────────────────────────────────┬───────────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                              Role 03                                 │  Persistence & WAL
└──────────────────────────────────┬───────────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                              Role 02                                 │  Event Bus & Ring Buffers
└──────────────────────────────────┬───────────────────────────────────┘
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                              Role 01                                 │  Core Domain Model
└──────────────────────────────────────────────────────────────────────┘
```

## Role Index

| Role | Layer | Responsibility | Crate(s) |
| :--- | :--- | :--- | :--- |
| [01](01_options_market_maker.md) | 15 | Automated quoting & inventory skew | `phixum-strategy` |
| [02](02_volatility_arbitrageur.md) | 12 | Arbitrage-free surface validation | `phixum-pricing` |
| [03](03_delta_neutral_hedger.md) | 09 | Dynamic gamma scalping & band hedging | `phixum-strategy` |
| [04](04_execution_algo_trader.md) | 14 | TWAP, VWAP, Iceberg execution | `phixum-trading` |
| [05](05_chief_risk_officer.md) | 13 | VaR, Expected Shortfall, collateral | `phixum-risk` |
| [06](06_quantitative_researcher.md) | 11 | Autodiff & manifold calibration | `phixum-ml` |
| [07](07_portfolio_manager.md) | 10 | Multi-asset margin & drawdown controls | `phixum-portfolio` |
| [08](08_latency_engineer.md) | 05 | Zero-lock event bus & sub-µs transit | `phixum-network` |
| [09](09_exchange_connectivity.md) | 06 | WebSocket/REST gateway adapters | `phixum-adapters` |
| [10](10_clearing_settlement.md) | 03 | WAL persistence & deterministic replay | `phixum-persistence` |
| [11](11_structured_products.md) | 08 | Exotic payoffs & correlation trades | `phixum-backtest` |
| [12](12_market_data_engineer.md) | 04 | L2/L3 order book reconstruction | `phixum-data` |
| [13](13_cross_venue_arbitrageur.md) | 07 | Basis & funding rate arbitrage | `phixum-indicators` |
| [14](14_compliance_surveillance.md) | 01 | Spoofing guards & immutable auditing | `phixum-model` |
| [15](15_distributed_systems_architect.md) | 02 | Block-STM & Rayon parallel scheduling | `phixum-core` |
| [16](16_trading_desk_tech_lead.md) | 16 | Node orchestration & production reliability | `phixum-node` |
