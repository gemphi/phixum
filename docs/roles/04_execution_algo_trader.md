# Role 04: Execution Algo Trader

## 1. Executive Mandate

The **Execution Algo Trader** designs and executes optimal order routing algorithms (TWAP, VWAP, Iceberg, Sniper) to minimize market impact, reduce adverse selection, and achieve price improvement on large institutional option blocks.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 14: Execution & Algorithmic Orders   │ ◄── [Smart Order Router & Slicers]
              └───────────────────────┬──────────────────────┘
                                      │ (Child Order Slices)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 06: Exchange Adapters (Deribit)      │
              └───────────────────────┬──────────────────────┘
                                      │ (Fills & Confirmations)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 04: Market Data Order Book Pipeline  │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Time-Weighted Average Price (TWAP)**: Uniformly distributes order volume across $N$ discrete time slices $T_k = T_0 + k \cdot \Delta t$.
- **Iceberg Order Execution**: Exposes visible quantity $Q_{\text{visible}}$ while maintaining hidden reserve $Q_{\text{hidden}}$, replenishing upon fill.
- **Sniping & Passive Posting**: Optimizes limit order queue positioning to capture spread without crossing into taker fees.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **TWAP Slicer** | `TwapExecutor` | `phixum-trading` | Slices large orders across configurable time intervals |
| **Iceberg Slicer** | `IcebergExecutor` | `phixum-trading` | Dynamically reveals peak volume to minimize market footprint |
| **Matching Engine** | `MatchingEngine` | `phixum-execution` | Simulates fill priority and manages order lifecycle state transitions |
