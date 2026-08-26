# Role 03: Delta-Neutral Hedger

## 1. Executive Mandate

The **Delta-Neutral Hedger** manages aggregate portfolio delta exposure, executing continuous gamma scalping and discrete band-based hedging in underlying spot and perpetual futures markets while minimizing transaction friction.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 15: Quantitative Strategies          │ ◄── [Delta-Hedger Strategy]
              └───────────────────────┬──────────────────────┘
                                      │ (Hedge Rebalance Orders)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 10: Portfolio Management Engine      │
              └───────────────────────┬──────────────────────┘
                                      │ (Aggregate Net Delta)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 12: Parallel Block-STM Greeks        │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Band-Based Hedging (Asymmetric Asymptotic Bands)**:
  $$\Delta_{\text{portfolio}} \notin [-\delta_{\text{threshold}}, +\delta_{\text{threshold}}] \implies \text{Submit Hedge}(\text{Size} = -\Delta_{\text{net}})$$
- **Gamma Scalping**: Exploits localized spot fluctuations by buying low / selling high against long gamma positions to fund theta decay.
- **Transaction-Cost-Aware Rebalancing**: Weighs expected hedge slippage against inventory delta variance.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Delta Hedger** | `DeltaHedger` | `phixum-strategy` | Triggers discrete rebalances when outside configured delta bands |
| **Parallel Greeks** | `ParallelGreeksEngine` | `phixum-strategy` | Computes portfolio-wide Greeks concurrently via Rayon |
| **Position Tracker** | `PositionTracker` | `phixum-portfolio` | Maintains real-time net inventory across options and spot |
