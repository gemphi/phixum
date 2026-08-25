# Execution Task Topology & Scheduling (`TASK.md`)

This document details the async execution model, thread scheduling, and priority allocations of the `phixum-execution` module.

---

## 1. Execution Task Allocation

Order lifecycle tracking and local matching run under cooperative, non-blocking asynchronous tasks managed by the Tokio runtime scheduler:

```
[Tokio Worker Pool] ➔ [OrderManager Monitor Task] ➔ [Reconciliation Loop] (Cooperative)
```

* **Cooperative Multitasking**: All network I/O, bisections, and polling loops within the `OrderManager` yield execution using `.await` blocks, ensuring high responsiveness across the shared Tokio thread pool.
* **Latency Simulation**: In paper-trading mode, network round-trips are simulated using Tokio’s non-blocking timers (`tokio::time::sleep`), avoiding thread blocking.

---

## 2. CPU Scheduling Invariants

* **Task Priority**: Execution tasks operate with Medium scheduling priority, lower than raw WebSocket parsing and Quoting loops, but higher than database persistence and telemetry scrapers.
* **Pre-allocated Event Channels**: Communication between the `OrderManager` and the exchange client uses pre-allocated, bounded channels to prevent memory reallocations during high-velocity trading bursts.
