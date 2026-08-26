# Quantitative Pricing & Volatility Architecture (`JOB.md`)

Maps the specific quantitative engineering targets, mathematical invariants, and responsibilities associated with **Role 02: Volatility Arbitrageur** and **Role 06: Quantitative Researcher** within the `phixum-pricing` crate.

---

## 1. Targeted Role Invariants

* **Role 02: Volatility Arbitrageur & Role 06: Quantitative Researcher**:
  * *Codebase Ownership*: `phixum-pricing` and associated mathematical models.
  * *Mastery Proofs*: Dual-precision analytical BSM implementations, convergent Halley/Brent root solvers, and arbitrage-free volatility surface calibrators.

---

## 2. Daily Engineering Routine (Dailies)

```text
09:00 (Smile Audit) ──► 11:00 (Rayon Reduction Optimization) ──► 14:00 (Delta Neutral Hedging Loops)
```

* **09:00 - Smile & Skew Calibration**: Review market-maker quoting logs to audit local volatility surface interpolation against live exchange implied volatility curves.
* **11:00 - Parallel Greeks Audit**: Optimize parallel Rayon reduction boundaries to keep aggregate Greeks calculation under the strict 10ms deadline.
* **14:00 - Solver Epsilon Tuning**: Calibrate Halley and Brent solver parameters to optimize convergence speeds across deep out-of-the-money and deep in-the-money options contracts.

---

## 3. Core Crate Implementation Tasks

* **Generic Math Pipeline**: Guarantee that all pricing models are generic over floating-point parameters, enabling runtime selection between $f32$ hot-path execution and $f64$ risk aggregation.
* **Safety & Convergence Invariants**: Implement fallback Brent bisections inside implied volatility solvers to prevent local divergence near boundaries.
* **Forward-Mode Autodiff**: Use dual numbers (`Dual`) for exact closed-form Greeks computation in a single forward pass.
