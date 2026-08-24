# Keyrock Engineering Role Targets (`JOB.MD`)

phixum is designed to fulfill every core technical requirement across Keyrock's three premium engineering roles.

## 1. Role Responsibility Tree

```
                      [Head of Engineering: Options]
                      (Platform Architecture & DevOps)
                                     │
                 ┌───────────────────┴───────────────────┐
                 ▼                                       ▼
    [Technical Lead: Rust]                 [Engineering Lead: Options]
 (Low-Latency & Safe Concurrency)             (Quant Math & ML Strategy)
```

## 2. Core Mastery Matrix

* **Technical Lead: Rust (Platform)**
  * *Requirements*: Zero-lock multi-core concurrency, custom event bus routing, infallible safety.
  * *Codebase Proofs*: `phixum-network` (InfallibleMutex, lock-free ArcSwap), `phixum-persistence` (Three-Phase Commits).

* **Engineering Lead: Options (Quantitative)**
  * *Requirements*: Dynamic options pricing models, multi-core portfolio aggregates, volatility surfaces.
  * *Codebase Proofs*: `phixum-pricing` (Dual-precision generic BSM, Halley solver), `phixum-strategy` (Rayon-based Block-STM Greeks).

* **Head of Engineering: Options (Systems Architecture)**
  * *Requirements*: Cloud-native deployment (IaC), continuous retraining, risk protection.
  * *Codebase Proofs*: `phixum-risk` (Move-inspired Linear Resources), `phixum-ml` (Shadow Mode, Model Registry).
