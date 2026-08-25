# `phixum-common`

High-performance time clocks, lock-free circular ring buffers, and deterministic ID generators for live execution and historical backtesting.

---

## Overview

`phixum-common` decouples time sources and sequence generation across live production and simulation environments. By abstracting the `Clock` interface, the entire pricing, risk, and quoting pipeline can be deterministically stepped during backtesting without race conditions or thread sleeps.

```mermaid
graph TD
    subgraph "Clock Sources"
        LC[LiveClock] -->|Wall Time| Engine[Trading Engine]
        TC[TestClock] -->|Deterministic Step| Engine
    end
    subgraph "Data Structures"
        RB[RingBuffer<T>] -->|O(1) Circular FIFO| Stream[Tick & Event Queue]
        ID[IdGenerator] -->|Atomic Monotonic| Client[Order Submissions]
    end
```


---

## Implementation Details

* **`LiveClock`**: Zero-cost wrapper over the hardware system clock.
* **`TestClock`**: Atomic `u64` timestamp stepper providing exact microsecond/nanosecond control during historical replays.
* **`RingBuffer<T>`**: Fixed-capacity ring buffer with overwrite semantics on full buffer, avoiding heap reallocations on the quoting hot path.
* **`IdGenerator`**: Thread-safe atomic monotonic sequence sequencer and UUIDv4 generator.

---

## Module Organization

```
phixum-common
├── Cargo.toml
├── README.md
└── src
    ├── lib.rs          # Re-exports and unit tests
    ├── clock.rs        # Clock traits and Live/Test implementations
    ├── buffer.rs       # Fixed-capacity FIFO RingBuffer
    └── id.rs           # Atomic monotonic and UUID generators
```
