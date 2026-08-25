# Keyrock Options Head Career Path (`JOB.md`)

Maps the specific engineering targets, responsibilities, and daily routines of the **Head of Engineering: Options** within the `phixum-risk` codebase.

---

## 1. Targeted Role Invariants

* **Head of Engineering: Options (Orchestration Node)**:
  * *Codebase Ownership*: `@/crates/phixum-risk` and overall platform risk architecture.
  * *Mastery Proofs*: Compilation safety, non-copyable linear types, pre-trade check cascades, and multi-tenant margin systems.

---

## 2. Daily Engineering Routine (Dailies)

```
10:00 (IaC & EKS Audit) ➔ 12:00 (Model Registry Review) ➔ 15:00 (Gateway Limits Calibration)
```

* **10:00 - Infrastructure & Scalability**: Verify Terraform IAM boundaries, EKS container replication limits, and RDS database failover configurations.
* **12:00 - Risk Model Validation**: Audit promotion parameters in the Model Registry, checking that newly promoted spread models respect strict risk gateway boundaries.
* **15:00 - Limit Calibration**: Review real-time risk logs and calibrate position limits (max Delta/Vega) based on changing market conditions.

---

## 3. Core Crate Implementation Tasks

* **Linear Assets Enforcements**: Enforce strict linear, compile-time move semantics on collateral resources to prevent asset duplication or loss.
* **Infallible Locks Audit**: Guarantee that all shared state locks use `InfallibleMutex` or `InfallibleRwLock` and contain no `.await` boundaries within their active guard scopes.
* **Performance Optimisation**: Ensure pre-trade risk evaluations take less than 1 microsecond, maintaining microsecond-level order routing.
