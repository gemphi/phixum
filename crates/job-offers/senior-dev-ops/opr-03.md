# OPR-03 · Network Concurrency & Memory Leak Prevention

## Motivation
High-frequency trading engines require highly predictable memory usage and execution paths. Standard synchronization primitives, such as OS-level mutexes, introduce context-switching latency and run the risk of thread-lock condition states if a lock becomes poisoned after a panic. Furthermore, heap allocations on the hot path (during order parsing or Greeks calculations) trigger garbage-collector-like fragmentation or OS memory request delays. Designing lock-free read interfaces and profiling thread safety guarantees ultra-low quoting latency and prevents memory leak degradation over time.

## Industry Best Practices
1. **Lock-Free Read Primitives**: Frequently accessed state (such as order books, market spot feeds, or volatility grids) should support lock-free atomic updates (e.g. using `arc-swap` or atomic pointer swaps) so that reader threads are never blocked by writers.
2. **Avoiding poisoned states**: Standard library locks block access completely if a thread panics while holding a lock. Industry standard HFT wrappers immediately abort or panic with clear context to avoid corrupted state corruption.
3. **Zero-Heap Allocation on Hot Paths**: Utilizing stack-allocated containers (like `SmallVec` or `TinyVec`) with inline elements to prevent heap interaction during common events.

## Decisions & Justification in PHIXUM
* **Infallible Synchronisation wrappers**: PHIXUM implements [phixum-network](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-network) which wraps standard library mutexes into `InfallibleMutex` and `InfallibleRwLock`. Instead of propagating a poisoned lock, these wrappers call `.expect()` upon acquisition, triggering a structured panic to protect state integrity:
  ```rust
  pub fn lock(&self) -> MutexGuard<'_, T> {
      self.inner.lock().expect("infallible: lock cannot be poisoned in correct code")
  }
  ```
* **Zero-Allocation Collections**: Inside the in-memory matching core ([phixum-execution](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-execution)), price-time priority levels store orders using `SmallVec<[RestingOrder; 4]>`. Because typical order book depth features 4 or fewer orders per level, allocations are completely inline on the stack.
* **Lock-Free Snapshots**: All state metrics, portfolio Greeks updates, and option chain slices are loaded by the Quote Engine using `ArcSwap::load()`, eliminating mutex contention on the hot path.

## Operational Gains
* **Latency Jitter Elimination**: Removing mutex contention on the quote path keeps P99 latency stable, avoiding OS thread preemption.
* **Leak Detection**: Automated profiling pipelines run nightly using Valgrind and heaptrack to ensure that high-throughput network buffers do not leak memory during sustained WS feeds.
