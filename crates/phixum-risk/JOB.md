# Risk Management & Collateral Architecture (`JOB.md`)

Maps the specific risk targets, mathematical invariants, and responsibilities of **Role 05: Chief Risk Officer** within the `phixum-risk` crate.

---

## 1. Targeted Role Invariants

* **Role 05: Chief Risk Officer (CRO)**:
  * *Codebase Ownership*: `phixum-risk` and associated pre-trade policy interceptors.
  * *Mastery Proofs*: Move-inspired linear collateral typestates (`CollateralResource`), pre-trade risk gateways (`RiskGateway`), and multi-tier position limit trackers.

---

## 2. Daily Engineering Routine (Dailies)

```text
08:00 (Collateral Audit) ──► 12:00 (VaR & Margin Buffer Verification) ──► 16:30 (Stress Test Simulation)
```

* **08:00 - Collateral Solvency Audit**: Verify linear collateral pool invariants across all active accounts.
* **12:00 - Pre-Trade Gate Latency Audit**: Ensure pre-trade risk validation executes under $5\mu\text{s}$.
* **16:30 - Extreme Tail-Risk Simulation**: Run Monte Carlo stress tests against extreme market volatility scenarios.

---

## 3. Core Crate Implementation Tasks

* **Linear Collateral Typestates**: Prevent double-spending and leakage of capital assets via Rust affine ownership.
* **Pre-Trade Interception**: Evaluate order size, max notional, and margin requirements before gateway dispatch.
* **Emergency Circuit Breakers**: Implement instant multi-order cancellation triggers on volatility spikes.
