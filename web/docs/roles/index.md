---
id: index
title: 16 System Roles
sidebar_position: 1
---

# 16 Institutional Quantitative Roles

The **Phixum** options trading engine structures framework responsibilities across **4 modular tiers** and **16 neutral quantitative roles**, mapped directly to our event-driven crate graph.

---

## 1. Modular 4-Tier Ascending Step Hierarchy

```text
                          ┌───────────────────────────┐
                          │ Tier 4: App & Strategy    │
                          │ Roles 16 · 15 · 14        │
                          │ Node · Strategy · Exec    │
                          └─────────────┬─────────────┘
                                        │
                                        ▼
                  ┌───────────────────────────────────────────┐
                  │ Tier 3: Quantitative Pricing & Risk       │
                  │ Roles 13 · 12 · 11                        │
                  │ Risk Gateway · Vol Surface · ML Autodiff  │
                  └─────────────────────┬─────────────────────┘
                                        │
                                        ▼
          ┌───────────────────────────────────────────────────────────┐
          │ Tier 2: Portfolio & Analytics                             │
          │ Roles 10 · 09 · 08 · 07                                  │
          │ Margin · Delta Hedging · Backtesting · Indicator Signals  │
          └─────────────────────────────┬─────────────────────────────┘
                                        │
                                        ▼
  ┌───────────────────────────────────────────────────────────────────────────┐
  │ Tier 1: Infrastructure & Ingestion                                        │
  │ Roles 06 · 05 · 04 · 03 · 02 · 01                                        │
  │ Adapters · Network · Market Data · Persistence · Event Bus · Domain Model │
  └───────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Institutional Role Matrix

### Tier 4: Application & Strategy Orchestration
| Role | Title | Core Invariant & Crate |
| :--- | :--- | :--- |
| **Role 16** | **Trading Desk Tech Lead** | High-availability daemon lifecycle (`phixum-node`) |
| **Role 15** | **Options Market Maker** | Continuous two-sided quotation & inventory penalties (`phixum-strategy`) |
| **Role 14** | **Execution Algo Trader** | Smart order routing, TWAP & Iceberg execution (`phixum-trading`) |

### Tier 3: Quantitative Pricing & Risk
| Role | Title | Core Invariant & Crate |
| :--- | :--- | :--- |
| **Role 13** | **Chief Risk Officer** | Move linear collateral typestates & real-time VaR (`phixum-risk`) |
| **Role 12** | **Volatility Arbitrageur** | Arbitrage-free Dupire PDE local vol surfaces (`phixum-pricing`) |
| **Role 11** | **Quantitative Researcher** | Automatic differentiation Greeks & parameter calibration (`phixum-ml`) |

### Tier 2: Portfolio & Analytics
| Role | Title | Core Invariant & Crate |
| :--- | :--- | :--- |
| **Role 10** | **Portfolio Manager** | Cross-margin optimization & portfolio Greeks (`phixum-portfolio`) |
| **Role 09** | **Delta-Neutral Hedger** | Automated underlying delta rebalancing (`phixum-analysis`) |
| **Role 08** | **Structured Products Desk** | Exotic option pricing & structured notes (`phixum-backtest`) |
| **Role 07** | **Cross-Venue Arbitrageur** | Cross-exchange basis & funding rate capture (`phixum-indicators`) |

### Tier 1: Infrastructure & Market Connectivity
| Role | Title | Core Invariant & Crate |
| :--- | :--- | :--- |
| **Role 06** | **Exchange Connectivity** | Ultra-low latency WebSocket JSON-RPC adapters (`phixum-deribit`) |
| **Role 05** | **Latency Engineer** | Zero-lock ring buffers & CPU core pinning (`phixum-network`) |
| **Role 04** | **Market Data Engineer** | L2 order book construction & Order Flow Imbalance (`phixum-data`) |
| **Role 03** | **Clearing & Settlement** | Write-ahead logging & deterministic replay (`phixum-persistence`) |
| **Role 02** | **Systems Architect** | Event-driven lock-free message bus (`phixum-core`) |
| **Role 01** | **Compliance & Surveillance** | Deterministic domain primitives & audit trails (`phixum-model`) |
