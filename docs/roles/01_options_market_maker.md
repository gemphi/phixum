# Role 01: Options Market Maker

## 1. Executive Mandate

The **Options Market Maker** is responsible for deploying continuous, two-sided liquidity across option chains, managing inventory skew, and capturing the bid-ask spread while dynamically neutralizing directional delta risk.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 15: Quantitative Strategies          │ ◄── [Options Market Maker Engine]
              └───────────────────────┬──────────────────────┘
                                      │ (Two-Sided Quotes)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 14: Execution & Algorithmic Orders   │
              └───────────────────────┬──────────────────────┘
                                      │ (Validated Quotes)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 13: Real-Time Risk & Collateral      │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Two-Sided Quote Generation**: Computes optimal bid/ask quotes around theoretical values based on inventory penalties and implied volatility surfaces:
  $$\text{Bid} = P_{\text{theo}} - \frac{\text{Spread}}{2} - \gamma \cdot q$$
  $$\text{Ask} = P_{\text{theo}} + \frac{\text{Spread}}{2} - \gamma \cdot q$$
  where $q$ is current inventory inventory inventory position and $\gamma$ is the inventory risk aversion coefficient.
- **Dynamic Skew Adjustment**: Shifts quote midpoint relative to skew curvature and market order flow imbalance.
- **Auto-Hedging Triggers**: Automatically dispatches underlying hedge orders when aggregate portfolio delta breaches pre-configured risk bands.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Quote Engine** | `QuoteEngine` | `phixum-strategy` | Generates two-sided quotes with spread and quantity constraints |
| **Pricing Engine** | `BlackScholes` | `phixum-pricing` | Evaluates real-time theoretical option prices and analytical Greeks |
| **Risk Validation** | `RiskGateway` | `phixum-risk` | Enforces notional caps and collateral checks prior to quote placement |
| **Execution** | `MatchingEngine` | `phixum-execution` | Dispatches limit quotes to exchange gateways with microsecond latency |
