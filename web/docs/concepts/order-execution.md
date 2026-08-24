---
id: order-execution
title: Order Execution
---

Tracks order lifecycle states and provides deterministic, microsecond-level matching:

* **Order Manager**: Tracks state transitions (`Pending ➔ Fully Filled ➔ Cancelled`).
* **InMemory Matching Core**: BTreeMap pricing tree with cache-friendly `SmallVec` order buckets.
* **Pluggable Latency**: Simulates network latency over sandbox environments for high-fidelity backtesting.
