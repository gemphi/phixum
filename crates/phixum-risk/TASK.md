# Risk Synchronization & Locking Boundaries (`TASK.md`)

This document outlines the multi-threaded synchronization model and locking policies of the `phixum-risk` module.

---

## 1. Infallible Thread Synchronization

To secure positions and collateral pools across multiple concurrent tasks (e.g. WS Data threads vs. gRPC streaming threads), the module implements strict infallible locking:

```
[Concurrent Read Threads] ➔ InfallibleRwLock::read() ➔ [Zero Block Snapshot Loads]
[Writing Execution Task] ➔ InfallibleMutex::lock()  ➔ [Guaranteed Fast Updates]
```

* **InfallibleMutex & InfallibleRwLock**: Standard lock poisoning is dangerous in high-frequency trading. If a thread panics while holding a lock, our infallible wrappers immediately trigger a process-wide panic (`expect()`), letting the orchestrator restart a clean node.
* **Zero Mutex Contention**: Frequently-accessed portfolio Greeks are loaded from the lock-free `SharedGreeks` snapshot using atomic pointer reads, ensuring zero contention against incoming trading signals.

---

## 2. Lock Hold-Time Policies

* **Lock Scope Separation**: Lock guards are strictly scoped. They are never held across asynchronous `.await` boundaries, completely eliminating asynchronous deadlocks.
* **Pre-allocated Checks**: All mathematical evaluations of order risk are computed before acquiring position locks, minimizing lock hold times to sub-microsecond levels.
