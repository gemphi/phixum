# Keyrock Rust Lead Career Path (`JOB.md`)

Maps the specific engineering targets, responsibilities, and daily routines of the **Technical Lead: Rust** within the `phixum-execution` codebase.

---

## 1. Targeted Role Invariants

* **Technical Lead: Rust (Platform Node)**:
  * *Codebase Ownership*: `@/crates/phixum-execution` and multi-threaded matching engine performance.
  * *Mastery Proofs*: Cache-friendly data structures (inline SmallVec), $O(1)$ order index lookups, and clean async multitasking patterns.

---

## 2. Daily Engineering Routine (Dailies)

```
08:00 (Latency Histograms Review) ➔ 13:00 (Matching Engine Memory Manicure) ➔ 16:00 (High-Concurrency Load Testing)
```

* **08:00 - Latency Review**: Inspect Prometheus histograms of order-routing latency to locate queue bottlenecks.
* **13:00 - Memory & Cache Tuning**: Profile CPU cache-miss rates during high-velocity matching cycles, adjusting `SmallVec` sizing to keep data stack-allocated.
* **16:00 - Concurrency Auditing**: Perform stress-testing on concurrent order placements under extreme sandbox workloads (15k/sec) to verify safety.

---

## 3. Core Crate Implementation Tasks

* **Stack-Allocated Matching**: Structure the local order book utilizing pre-allocated arrays and avoid heap-allocated vectors inside matching loops.
* **Thread Safety**: Ensure all shared states inside the `OrderManager` use strict, infallible locks and have no asynchronous deadlock paths.
* **API Uniformity**: Guarantee that simulated execution clients and exchange connectors implement identical interfaces, facilitating seamless strategy promotions.
