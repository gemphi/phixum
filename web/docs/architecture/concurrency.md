---
id: concurrency
title: Concurrency Model
---

phixum implements lock-free read semantics for options market-making:

* **Lock-Free Reads**: Frequently-read states (Option Chains, Portfolio Greeks) use `ArcSwap` snapshots for zero-contention loads.
* **Infallible Mutex**: Critical lock synchronization uses `InfallibleMutex` and `InfallibleRwLock`, which crash-fast immediately upon lock poisoning.
* **Work-Stealing Reduction**: Offloads CPU-intensive Black-Scholes math to dedicated Rayon thread-pools to keep the Tokio event loop unblocked.
