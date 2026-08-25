# Quoting Task Topology & Scheduling (`TASK.md`)

This document details the async task topology and scheduling policies of the `phixum-strategy` crate.

---

## 1. Thread Pinning & Core Allocation

To guarantee sub-millisecond options pricing under volatile market conditions, quoting loops use dedicated, pinned cores:

```
[Incoming Market Stream] ➔ Pinned Task (Core 0) ➔ [SPSC EventBus] ➔ Pinned Task (Core 1)
```

* **Core 1 Pinning**: The `quote_loop` task (which manages local vol surface interpolation, spread tuning, and quoting decisions) is pinned directly to Thread Core 1. This isolates quoting from network packet processing (Core 0).
* **Rayon Math Isolation**: Heavy, multi-tenant portfolio Greeks calculations are offloaded to a dedicated Rayon worker pool. This ensures that CPU-bound math never blocks the quoting event loop.

---

## 2. Task Specifications

* **Execution Priority**: The `quote_loop` task operates with High/Immediate priority, ensuring that spot rate changes trigger quote evaluations immediately.
* **Channel Bounds**: Recalculated quotes are published over pre-allocated event channels, maintaining throughput above 10,000 updates/sec.
