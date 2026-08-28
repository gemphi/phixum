---
id: order-execution
title: Algorithmic Order Execution & Slicing
sidebar_position: 4
---

# Algorithmic Order Execution & Slicing

Phixum provides institutional execution algorithms designed to minimize market impact, capture spread, and optimize delta-hedging workflows across distributed trading venues.

```mermaid
%%{init: {'theme': 'base', 'themeVariables': {'background': 'transparent', 'mainBkg': 'transparent', 'nodeBorder': '#38bdf8', 'clusterBkg': 'transparent', 'clusterBorder': '#475569', 'lineColor': '#818cf8', 'textColor': '#f8fafc', 'primaryTextColor': '#f8fafc', 'nodeTextColor': '#f8fafc', 'edgeLabelBackground': '#0f172a'}}}%%
graph TD
    ParentOrder[Parent Hedge Order: 500 BTC Delta] --> Slicer[Execution Algo Slicer]
    
    subgraph Algos ["Execution Strategies"]
        Slicer --> TWAP[TWAP Slicer with Randomized Jitter]
        Slicer --> VWAP[VWAP Slicer with Intraday Volume Curve]
        Slicer --> Iceberg[Iceberg Order Manager]
        Slicer --> Pegged[Pegged Midpoint / Spread Capturer]
    end

    subgraph Router ["Smart Order Router (SOR)"]
        TWAP & VWAP & Iceberg & Pegged --> SOR[Cross-Venue Liquidity Router]
        SOR --> Deribit[Deribit DMA]
        SOR --> OKX[OKX DMA]
        SOR --> Paradigm[Paradigm RFQ Engine]
    end
```

---

## 1. Supported Execution Algorithms

### TWAP (Time-Weighted Average Price)
Slices parent volume into deterministic or randomized time bins to avoid telegraphing footprint to adverse selection bots:
- **Poisson Jitter**: Randomizes time intervals between children slices.
- **Dynamic Urgency**: Adjusts slice size based on portfolio delta drift speed.

### Iceberg & Display Logic
Protects market depth orders by revealing only a fraction of total order quantity on public L2 books while replenishing immediately upon execution.

### Cross-Venue Smart Order Routing (SOR)
Analyzes fee structures, maker rebates, bid-ask spreads, and depth across connected crypto and traditional derivatives venues to route parent chunks to maximum fill probability.
