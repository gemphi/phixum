# Role 12: Market Data Infrastructure Engineer

## 1. Executive Mandate

The **Market Data Infrastructure Engineer** builds the real-time order book reconstruction pipelines, L2/L3 depth snapshot maintainers, and tick aggregation feeds with sub-millisecond data freshness.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 04: Market Data Pipeline & L2/L3     │ ◄── [Order Book Maintenance Engine]
              └───────────────────────┬──────────────────────┘
                                      │ (Depth Snapshots & Deltas)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 07: Statistical Indicators & Signals │
              └───────────────────────┬──────────────────────┘
                                      │ (Market Microstructure Signals)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 15: Quantitative Strategies Engine   │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **L2/L3 Order Book Maintenance**: Fast delta-application on `BTreeMap` structures preserving price-time priority.
- **Microstructure Imbalance Metrics**:
  $$\text{OFI}(t) = \Delta Q_{\text{bid}}(t) - \Delta Q_{\text{ask}}(t)$$
- **Tick Buffering & Resampling**: Aggregates raw trades and quotes into fixed-time or volume-clock bar series.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Order Book** | `OrderBook` | `phixum-data` | High-performance in-memory limit order book |
| **Data Engine** | `DataEngine` | `phixum-data` | Dispatches market data events to registered strategy subscribers |
| **Tick Model** | `Tick` | `phixum-model` | Memory-efficient trade and quote data representation |
