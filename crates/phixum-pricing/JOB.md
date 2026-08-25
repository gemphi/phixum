# Keyrock Options Lead Career Path (`JOB.md`)

Maps the specific quantitative engineering targets, responsibilities, and daily routines of the **Engineering Lead: Options** within the `phixum-pricing` codebase.

---

## 1. Targeted Role Invariants

* **Engineering Lead: Options (Quantitative Node)**:
  * *Codebase Ownership*: `@/crates/phixum-pricing` and associated mathematical models.
  * *Mastery Proofs*: Dual-precision analytical BSM implementations, convergent Halley’s solvers, and local volatility surface calibrators.

---

## 2. Daily Engineering Routine (Dailies)

```
09:00 (Smile Audit) ➔ 11:00 (Rayon Reduction Optimization) ➔ 14:00 (Delta Neutral Hedging Loops)
```

* **09:00 - Smile & Skew Calibration**: Review market-maker quoting logs to audit local volatility surface interpolation against live exchange implied volatility curves.
* **11:00 - Parallel Greeks Audit**: Optimize parallel Rayon reduction boundaries to keep the aggregate Greeks calculation under the strict 10ms deadline.
* **14:00 - Solver Epsilon Tuning**: Calibrate the Halley solver parameters to optimize convergence speeds in highly out-of-the-money or deep-in-the-money options contracts.

---

## 3. Core Crate Implementation Tasks

* **Generic Math Pipeline**: Guarantee that all pricing models are generic over floating-point parameters, enabling runtime selection between f32 hot-path execution and f64 risk aggregation.
* **Safety & Convergence Invariants**: Implement fallback Newton bisections inside implied volatility solvers to prevent local divergence near boundaries (e.g. division by zero Volga).
* **Wide SIMD Vectorization**: Structure options calculations in contiguous vector layouts to facilitate automatic compilers vectorization (AVX2/AVX-512) for massive performance scaling.
