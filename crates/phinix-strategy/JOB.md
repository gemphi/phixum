# Keyrock Options Lead Career Path (`JOB.md`)

Maps the specific quantitative engineering targets, responsibilities, and daily routines of the **Engineering Lead: Options** within the `phixum-strategy` codebase.

---

## 1. Targeted Role Invariants

* **Engineering Lead: Options (Quantitative Node)**:
  * *Codebase Ownership*: `@/crates/phixum-strategy` and automated option quoting algorithms.
  * *Mastery Proofs*: Parallel portfolio Greeks reduction (Rayon), local vol surface interpolation, and delta hedging algorithms.

---

## 2. Daily Engineering Routine (Dailies)

```
09:00 (Smile Audit) ➔ 11:00 (Rayon Reduction Optimization) ➔ 14:00 (Delta Neutral Hedging Loops)
```

* **09:00 - Quoting Spread Analysis**: Review live market maker fill ratios and adjust volatility surface interpolation parameters.
* **11:00 - Rayon Pool Tuning**: Profile Rayon worker threads under high-volume spikes, tuning CPU core task allocations.
* **14:00 - Hedge Loop Auditing**: Review automated delta-hedging logs to ensure underlying trades maintain portfolio risk parameters within limits.

---

## 3. Core Crate Implementation Tasks

* **Parallel Greeks Aggregation**: Maintain the parallel Rayon reduction pipeline, keeping total portfolio risk evaluations under 10ms.
* **Lock-Free State Loading**: Ensure that all state reads within the quoting loops load atomic state snapshots using `ArcSwap` pointers.
* **Modular Code Sizing**: Structure strategy files into small, cohesive, and easily-testable modules, keeping files under the 200-line guideline.
