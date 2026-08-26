# Geometric System Tree (`TREE.MD`)

The **Phixum** platform is structured as a **single, unified, non-cyclic tree** of 16 modular layers architected on the NautilusTrader event-driven paradigm.

---

## 1. 16-Layer Ascending Architecture Tree

```text
                                  ┌───────────────────────────────┐
                                  │   Layer 16: Application & CLI │
                                  └───────────────┬───────────────┘
                                                  ▼
                               ┌─────────────────────────────────────┐
                               │ Layer 15: Quantitative Strategies   │
                               └──────────────────┬──────────────────┘
                                                  ▼
                         ┌─────────────────────────────────────────────────┐
                         │   Layer 14: Execution & Algorithmic Orders      │
                         └────────────────────────┬────────────────────────┘
                                                  ▼
                    ┌───────────────────────────────────────────────────────────┐
                    │       Layer 13: Real-Time Risk & Collateral Pools         │
                    └─────────────────────────────┬─────────────────────────────┘
                                                  ▼
               ┌─────────────────────────────────────────────────────────────────────┐
               │         Layer 12: Options Pricing, Vol Surface & Block Greeks       │
               └──────────────────────────────────┬──────────────────────────────────┘
                                                  ▼
          ┌───────────────────────────────────────────────────────────────────────────────┐
          │               Layer 11: Machine Learning & Adaptive Calibration               │
          └───────────────────────────────────────┬───────────────────────────────────────┘
                                                  ▼
     ┌─────────────────────────────────────────────────────────────────────────────────────────┐
     │                     Layer 10: Portfolio Management & Margin Engine                      │
     └────────────────────────────────────────────┬────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                           Layer 09: Quantitative Risk & Performance Analytics                     │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 08: Event-Driven Backtesting & Historical Simulation                  │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 07: Statistical Indicators & Signal Generators                        │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 06: Exchange Adapters & Protocol Drivers (Deribit, etc.)                  │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 05: High-Performance gRPC & WebSocket Transport                       │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                       Layer 04: Market Data Pipeline & L2/L3 Order Book Engine                    │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 03: Write-Ahead Log (WAL) Persistence & Deterministic Replay              │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 02: Zero-Lock Event Bus & Priority Ring-Buffer Network                    │
└─────────────────────────────────────────────────┬─────────────────────────────────────────────────┘
                                                  ▼
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│                   Layer 01: Core Domain Model, Types & Memory Foundations                         │
└───────────────────────────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Real-Time Event Bus & Execution Flowchart

```mermaid
flowchart TD
    subgraph "External Exchanges"
        E1[Deribit WebSocket]
        E2[OKX WebSocket]
        E3[Binance WebSocket]
    end

    subgraph "Layer 06: Adapters"
        A1[ExchangeAdapter & Protocol Drivers]
    end

    subgraph "Layer 02: Network & Event Bus"
        B1[Zero-Lock EventBus / PriorityQueue]
    end

    subgraph "Layer 04: Market Data Engine"
        D1[OrderBook Maintenance & Depth Aggregator]
    end

    subgraph "Layer 12: Quantitative Pricing"
        P1[Black-Scholes & Vol Surface Manifold]
        P2[Parallel Block-STM Greeks Engine]
    end

    subgraph "Layer 15: Quantitative Strategies"
        S1[Options Market Maker QuoteEngine]
        S2[Delta-Neutral Hedger]
    end

    subgraph "Layer 13: Risk & Collateral"
        R1[Pre-Trade RiskGateway & CollateralPool]
    end

    subgraph "Layer 14: Execution Engine"
        X1[MatchingEngine & TWAP/Iceberg Slicers]
    end

    subgraph "Layer 03: Persistence"
        W1[WAL Buffer & State Snapshotter]
    end

    E1 --> A1
    E2 --> A1
    E3 --> A1
    A1 -->|Raw Ticks| B1
    B1 --> D1
    D1 --> P1
    P1 --> P2
    P2 --> S1
    P2 --> S2
    S1 -->|New Quotes| R1
    S2 -->|Hedge Orders| R1
    R1 -->|Validated Orders| X1
    X1 -->|Fill Events| W1
    X1 -->|Outbound Orders| A1
```

---

## 3. Layer Connectivity & Data Contracts

| Layer | Component | Inputs | Outputs | Communication Pattern |
| :--- | :--- | :--- | :--- | :--- |
| **16** | `phixum-node` | CLI arguments, TOML config | System startup, graceful drain | Process lifecycle |
| **15** | `phixum-strategy` | OrderBook, VolSurface, Greeks | Desired Quotes, Rebalance orders | Event-driven actor loop |
| **14** | `phixum-execution` | Strategy orders | Child slices, fills, cancels | State machine transitions |
| **13** | `phixum-risk` | Proposed orders, Account balance | Approved / Rejected orders | Move linear ownership |
| **12** | `phixum-pricing` | Strike, Maturity, Spot, Rates | Prices, Analytical Greeks, IV | Pure functional Rayon reduction |
| **11** | `phixum-ml` | Historical ticks, Features | Calibrated SABR/Tensor params | Async background retraining |
| **10** | `phixum-portfolio` | Fills, Margin requirements | Net positions, Equity, PnL | Atomic ArcSwap state store |
| **09** | `phixum-analysis` | PnL vectors, Equity curves | Sharpe, Sortino, VaR, MaxDD | Vectorized math calculations |
| **08** | `phixum-backtest` | Historical tick stream | Simulated fills, PnL reports | Event replay engine |
| **07** | `phixum-indicators`| Market depth, Trades | Microstructure imbalance, Basis | Circular rolling windows |
| **06** | `phixum-adapters` | Exchange JSON/Binary protocols| Normalized MarketEvents | Non-blocking async I/O |
| **05** | `phixum-grpc` | Remote client requests | Binary protobuf responses | HTTP/2 bidirectional streaming |
| **04** | `phixum-data` | Depth updates, Trade ticks | L2/L3 OrderBook snapshots | Fast BTreeMap delta engine |
| **03** | `phixum-persistence`| State mutations, Fills | Immutable WAL logs, Snapshots | Zero-lock append ring buffer |
| **02** | `phixum-network` | Cross-thread messages | High-priority event dispatch | Bounded lock-free ring queue |
| **01** | `phixum-model` | Primitive integers, floats | Infallible domain value types | Zero-cost newtype wrappers |
