---
sidebar_position: 1
id: overview
title: Architecture Overview
---

# Architecture Overview

**Phixum** is an institutional-grade, event-driven quantitative finance and options trading engine architected on the [NautilusTrader](https://nautilustrader.io) paradigm. It prioritizes sub-microsecond determinism, lock-free concurrency, and mathematical pricing precision.

---

## 1. 16-Layer NautilusTrader Architecture (4 Modular Tiers)

The system is organized into **4 modular tiers** encompassing **16 distinct layers**, mapped directly to our **16 institutional quantitative trading roles**:

```text
                          ┌───────────────────────────┐
                          │ Tier 4: App & Strategy    │
                          │ Layers 16 · 15 · 14       │
                          │ Node · Strategy · Exec    │
                          └─────────────┬─────────────┘
                                        │
                                        ▼
                  ┌───────────────────────────────────────────┐
                  │ Tier 3: Quantitative Pricing & Risk       │
                  │ Layers 13 · 12 · 11                       │
                  │ Risk Gateway · Vol Surface · ML Autodiff  │
                  └─────────────────────┬─────────────────────┘
                                        │
                                        ▼
          ┌───────────────────────────────────────────────────────────┐
          │ Tier 2: Portfolio & Analytics                             │
          │ Layers 10 · 09 · 08 · 07                                  │
          │ Margin · Delta Hedging · Backtesting · Indicator Signals  │
          └─────────────────────────────┬─────────────────────────────┘
                                        │
                                        ▼
  ┌───────────────────────────────────────────────────────────────────────────┐
  │ Tier 1: Infrastructure & Ingestion                                        │
  │ Layers 06 · 05 · 04 · 03 · 02 · 01                                        │
  │ Adapters · Network · Market Data · Persistence · Event Bus · Domain Model │
  └───────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Core Architectural Invariants

| Invariant | Implementation Mechanism | System Guarantee |
| :--- | :--- | :--- |
| **Lock-Free Reads** | `arc_swap::ArcSwap` atomic pointer swap | Zero lock contention on the hot-path quote generation loop |
| **Block-STM Concurrency** | Multi-version speculative parallel execution | Linear throughput scaling for batch portfolio Greeks reduction |
| **Linear Collateral** | Move-VM inspired linear resource typestates | Compile-time prevention of double-spend and collateral over-allocation |
| **Arbitrage-Free Surfaces** | Breeden-Litzenberger risk-neutral density ($g(K) \ge 0$) | Mathematically guaranteed absence of butterfly and calendar arbitrage |
| **Microsecond Latency** | `crossbeam::channel` bounded lockless ring buffers | Sub-50 microsecond tick-to-trade internal processing latency |

---

## 3. Crate Dependency DAG (18 Modular Crates)

```text
phixum-node (CLI / Daemon Orchestration)
 └── phixum-strategy (QuoteEngine, MarketMaker, VolArb)
      └── phixum-execution (OrderManager, TWAP, Iceberg)
           ├── phixum-risk (RiskGateway, Move Collateral)
           │    └── phixum-pricing (Black-Scholes, VolSurface, Autodiff)
           │         └── phixum-model (Domain Primitives, Invariants)
           ├── phixum-deribit (WebSocket, JSON-RPC 2.0)
           │    └── phixum-network (InfallibleMutex, Priority Queue)
           └── phixum-persistence (Write-Ahead Log, WAL Buffer)
```

---

## 4. End-to-End Trading Event Loop

```mermaid
%%{init: {'theme': 'base', 'themeVariables': {'background': 'transparent', 'mainBkg': 'transparent', 'nodeBorder': '#38bdf8', 'clusterBkg': 'transparent', 'clusterBorder': '#475569', 'lineColor': '#38bdf8', 'textColor': '#ffffff', 'primaryTextColor': '#ffffff', 'nodeTextColor': '#ffffff', 'edgeLabelBackground': '#0f172a'}}}%%
sequenceDiagram
    autonumber
    participant D as Deribit Exchange
    participant A as DeribitAdapter
    participant B as EventBus
    participant P as PricingEngine
    participant S as StrategyDesk
    participant R as RiskGateway
    participant E as ExecutionEngine

    D->>A: WebSocket OrderBook L2 Tick
    A->>B: Publish MarketTickEvent
    B->>P: Dispatch to VolSurface Manager
    P->>P: Forward Autodiff Greeks & IV Surface
    P->>S: Stream GreeksUpdate
    S->>R: Propose Two-Sided Quotes
    R->>R: Verify Move Collateral Resource
    R->>E: Authorize Validated OrderRequest
    E->>D: Dispatch Signed LimitOrder
```

---

## 5. Next Steps

- Explore the **[16 Institutional Roles](../roles/index.md)**.
- Read the **[Options Pricing Mathematical Specification](../concepts/options-pricing.md)**.
- Inspect the **[Crate Dependency Graph](./crates.md)**.
