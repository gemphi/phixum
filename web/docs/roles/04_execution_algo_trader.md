# Role 04: Execution Algo Trader

## 1. Executive Mandate

The **Execution Algo Trader** transforms high-level strategy intents into optimal discrete exchange orders, utilizing dynamic order slicing algorithms (TWAP, Iceberg, Volume Participation) to minimize adverse selection, market impact, and fee footprints.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 14: Execution & Algorithmic Orders   │ ◄── [Execution Slicers]
              └───────────────────────┬──────────────────────┘
                                      │ (Child Order Slices)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 06: Exchange Adapters & Gateway      │
              └───────────────────────┬──────────────────────┘
                                      │ (Market Order Books)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 04: Market Data & OFI Ingestion      │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Time-Weighted Average Price (TWAP)**: Uniformly distributes order volume across `N` discrete time slices:
  ```math
  T_k = T_0 + k * Delta_t
  ```
- **Iceberg Order Execution**: Exposes visible quantity `Q_visible` while maintaining hidden reserve `Q_hidden`, replenishing upon fill.
- **Sniping & Passive Posting**: Optimizes limit order queue positioning to capture spread without crossing into taker fees.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **TWAP Slicer** | `TwapExecutor` | `phixum-trading` | Slices large orders across configurable time intervals |
| **Iceberg Slicer** | `IcebergExecutor` | `phixum-trading` | Dynamically reveals peak volume to minimize market footprint |
| **Matching Engine** | `MatchingEngine` | `phixum-execution` | Simulates fill priority and manages order lifecycle state transitions |
