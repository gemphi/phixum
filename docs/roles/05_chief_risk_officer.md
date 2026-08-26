# Role 05: Chief Risk Officer (CRO)

## 1. Executive Mandate

The **Chief Risk Officer** establishes and enforces institutional risk boundaries, non-parametric Value-at-Risk (VaR), Expected Shortfall (CVaR), and Move-inspired linear collateral resource pools to prevent insolvency and liquidation.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 13: Real-Time Risk & Collateral      │ ◄── [Risk Gateway & Circuit Breakers]
              └───────────────────────┬──────────────────────┘
                                      │ (Pre-Trade Gatekeeper)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 09: Quantitative Risk & Analytics    │
              └───────────────────────┬──────────────────────┘
                                      │ (Real-Time Margin State)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 10: Portfolio Management Engine      │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Historical & Parametric Value-at-Risk (VaR)**:
  $$\text{VaR}_\alpha(X) = -\inf \{ x \in \mathbb{R} : F_X(x) > 1 - \alpha \}$$
- **Conditional Value-at-Risk (Expected Shortfall)**:
  $$\text{ES}_\alpha(X) = \mathbb{E}[-X \mid -X \ge \text{VaR}_\alpha(X)]$$
- **Linear Collateral Resource Pools (Move Typestate Pattern)**:
  Guarantees that collateral cannot be double-spent, leaked, or implicitly dropped across concurrent execution threads.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Risk Gateway** | `RiskGateway` | `phixum-risk` | Pre-trade interceptor evaluating order risk against strict limits |
| **Collateral Resource** | `CollateralResource` | `phixum-risk` | Move-inspired linear resource enforcing affine consumption |
| **Risk Metrics** | `RiskMetrics` | `phixum-analysis` | Computes historical VaR and Expected Shortfall on PnL vectors |
| **Risk Limits** | `RiskLimits` | `phixum-risk` | Maximum position, notional, and order rate threshold configurations |
