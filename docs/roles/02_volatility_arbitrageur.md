# Role 02: Volatility Arbitrageur

## 1. Executive Mandate

The **Volatility Arbitrageur** identifies and monetizes mispricings across the volatility surface, enforcing strict static and dynamic arbitrage-free conditions (butterfly spread non-negativity, calendar monotonicity, and skew convexities).

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 12: Options Pricing & Vol Surface    │ ◄── [Arbitrage-Free Surface Engine]
              └───────────────────────┬──────────────────────┘
                                      │ (Arbitrage Signals)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 15: Quantitative Strategies          │
              └───────────────────────┬──────────────────────┘
                                      │ (Multi-Leg Orders)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 14: Execution & Algorithmic Orders   │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Breeden-Litzenberger Risk-Neutral Density**:
  $$p(K) = e^{r T} \frac{\partial^2 C}{\partial K^2} \ge 0$$
  Enforces strictly non-negative butterfly spread densities across all strike strikes.
- **Calendar Spread Monotonicity**:
  $$\frac{\partial C}{\partial T} \ge 0$$
  Prevents negative total variance expansion across expiries.
- **Surface Smoothing Manifolds**: Tensor-product splines and SVI (Stochastic Volatility Inspired) surface representations.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Arbitrage Validator** | `ArbitrageValidator` | `phixum-pricing` | Verifies non-negative butterfly density and calendar arbitrage |
| **Vol Surface** | `VolSurface` | `phixum-pricing` | Interpolates implied volatility across strike-maturity space |
| **Root Solver** | `ImpliedVolSolver` | `phixum-pricing` | Halley/Brent root finding for instantaneous volatility extraction |
