# Execution & Order Management Architecture (`JOB.md`)

Maps the specific execution targets, invariants, and responsibilities of **Role 04: Execution Algo Trader** within the `phixum-execution` crate.

---

## 1. Targeted Role Invariants

* **Role 04: Execution Algo Trader**:
  * *Codebase Ownership*: `phixum-execution` and associated order matching engines.
  * *Mastery Proofs*: In-memory matching engines (`MatchingEngine`), deterministic order lifecycle state machines, and microsecond order routing.

---

## 2. Daily Engineering Routine (Dailies)

```text
09:15 (Slippage Audit) ──► 13:00 (Matching Engine Benchmark) ──► 17:00 (Fill Latency Profile)
```

* **09:15 - Fill Quality & Slippage Audit**: Analyze execution benchmark metrics against arrival price benchmarks.
* **13:00 - Matching Engine Benchmark**: Run synthetic load tests to ensure deterministic order state transitions under peak load.
* **17:00 - Latency Profiling**: Optimize lock-free order queues and message dispatch pipelines.

---

## 3. Core Crate Implementation Tasks

* **Deterministic Matching**: Implement in-memory order book matching supporting limit, market, and IOC order types.
* **Lifecycle State Machine**: Manage strict typestate transitions (`Submitted`, `PartiallyFilled`, `Filled`, `Cancelled`, `Rejected`).
* **Microsecond Routing**: Minimize serialization and thread-hopping overhead on order execution paths.
