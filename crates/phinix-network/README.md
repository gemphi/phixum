# `phixum-network` - SPSC Priority Message Bus & Infallible Lock Architecture

`phixum-network` provides lock-free inter-thread communication, bounded SPSC channel pipelines, and fail-fast poison-resilient synchronization primitives for the PHIXUM trading engine.

---

## 1. Architectural Mission & Invariant Guarantees

Standard synchronization primitives (`std::sync::Mutex`, unbounded channels) can introduce lock contention, memory bloat, and silent deadlocks on high-throughput quoting hot paths. `phixum-network` enforces bounded memory footprints and strict fail-fast error handling inspired by **Diem's safety kernel**.

```
       +-------------------------------------------------------+
       |             Network / Market Data Ingress Stream      |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |             EventBus Routing Engine                   |
       |                                                       |
       |  • SPSC Bounded Channel (Capacity = 4096)             |
       |  • Priority 0: Risk Limits & Market Feeds (Core 0)    |
       |  • Priority 1: Quoting & Strategy Engine (Core 1)     |
       |  • Priority 2: Persistent WAL & Telemetry Logging     |
       +-------------------------------------------------------+
                                  │
                 +----------------┴----------------+
                 │                                 │
                 ▼                                 ▼
   +---------------------------+     +---------------------------+
   |   InfallibleMutex Guard   |     |    Poison Panic Trigger   |
   |   • Zero-Cost Unwrapping  |     |    • Immediate Fast-Fail  |
   |   • Guarantees Poison Trap|     |    • Prevent Dirty States |
   +---------------------------+     +---------------------------+
```

---

## 2. Diem-Inspired Fail-Fast Infallible Locks

In Rust, when a thread panics while holding a `Mutex`, the lock becomes "poisoned". Catching and ignoring lock poison errors allows corrupted state to propagate to other threads.

`phixum-network` provides `InfallibleMutex<T>` and `InfallibleRwLock<T>`:
1. **Explicit Poison Panics**: If a poisoned lock is accessed, `InfallibleMutex` instantly panics the entire process rather than proceeding with corrupted memory state.
2. **Zero-Overhead Hot Path**: In normal execution, unwrapping is eliminated, guaranteeing zero runtime overhead.

```rust
use phixum_network::InfallibleMutex;

let state = InfallibleMutex::new(42);
{
    let mut guard = state.lock();
    *guard += 1;
} // Lock released cleanly
```

---

## 3. Lock-Free Priority Queue Routing

Messages traversing the `EventBus` are sorted by priority:
- **Priority 0 (Critical)**: Venue fills, liquidation warnings, risk threshold breaches.
- **Priority 1 (High)**: Top-of-book market depth updates, quoting clock ticks.
- **Priority 2 (Standard)**: Telemetry logs, audit records, WAL writes.

---

## 4. Module Organization

```
phixum-network
├── Cargo.toml
├── README.md
├── FLOW.md
└── src
    ├── lib.rs              # Re-exports and infallible lock definitions
    ├── event_bus.rs        # SPSC bounded EventBus implementation
    ├── priority_queue.rs   # Lock-free binary heap priority queue
    └── exchange_adapter.rs # Base exchange connector traits
```
