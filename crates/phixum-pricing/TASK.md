# Pricing Thread & Task Scheduling (`TASK.md`)

This document details the multi-threaded execution model and scheduling policies governing mathematical pricing tasks within the `phixum-pricing` crate.

---

## 1. Work-Stealing Execution Pool (Rayon)

To protect the asynchronous event loops from CPU-bound starvation, math calculations are completely isolated from the Tokio runtime scheduler:

```
[Tokio Event Thread] ➔ (Asynchronously offload) ➔ [Rayon Work-Stealing Pool] (Multi-Core CPU)
```

* **Rayon Thread Pool**: We allocate a dedicated thread pool for math tasks. This pool is separate from the Tokio worker pool, ensuring that heavy options pricing tasks never block networking, database I/O, or gRPC stream writers.
* **Work-Stealing Paradigm**: Rayon’s work-stealing scheduler guarantees optimal multi-core load balancing, automatically redistributing contract Greeks computations across all available CPU cores.

---

## 2. Multi-Core Task Scheduling

* **Concurrency Boundaries**: When a new spot price tick updates the option chain, calculations for hundreds of individual option strikes are distributed in parallel:
  ```rust
  contributions.par_iter().map(|c| compute_greeks(c)).collect()
  ```
* **Cooperative Thread Sharing**: Rayon worker threads operate with low priority compared to the core WebSocket polling threads (`ws_feed`), preserving low-latency network packet capture.
* **Zero Allocation Policy**: Every math step runs entirely inside pre-allocated memory buffers, completely eliminating standard heap allocation delays and GC overhead on the CPU hot path.
