# Role 11: Structured Products Structurer

## 1. Executive Mandate

The **Structured Products Structurer** engineers complex multi-leg option strategies, exotic payoffs (barrier options, digital options, autocallables), and correlation dispersion trades.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 08: Event-Driven Backtesting Engine  │ ◄── [Exotic Simulation Engine]
              └───────────────────────┬──────────────────────┘
                                      │ (Multi-Leg Payoff Vectors)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 12: Quantitative Options Pricing     │
              └───────────────────────┬──────────────────────┘
                                      │ (Analytical Greeks)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 15: Quantitative Strategies Engine   │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Multi-Leg Payoff Decomposition**: Decomposes complex structured notes into combinations of vanilla puts, calls, and zero-coupon bonds.
- **Monte Carlo Path Simulation**: Evaluates path-dependent barrier and Asian option values under stochastic volatility assumptions.
- **Correlation & Dispersion Analytics**: Computes implied correlation across index components vs index option implied volatility.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Pricing Engine** | `BlackScholes` | `phixum-pricing` | Exact analytical closed-form pricing across European options |
| **Autodiff Greeks** | `Dual` | `phixum-pricing` | Evaluates cross-Greeks (Vanna, Volga, Charm) simultaneously |
| **Backtest Simulator** | `BacktestEngine` | `phixum-backtest` | Simulates structured payoff performance over historical regimes |
