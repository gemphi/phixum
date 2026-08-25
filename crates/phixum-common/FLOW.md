# `phixum-common` Data Flow (`FLOW.md`)

Pictorial architecture and data flow for deterministic clock stepping and circular buffer queues.

---

## 1. Deterministic Clock Stepping Pipeline

```mermaid
sequenceDiagram
    autonumber
    participant Harness as Backtest Runner
    participant Clock as TestClock (AtomicU64)
    participant Engine as Quoting & Risk Engine

    Harness->>Clock: set_time(tick.timestamp_ns)
    Harness->>Engine: dispatch_tick(tick)
    Engine->>Clock: timestamp_ns()
    Clock-->>Engine: UnixNanoseconds(current_ns)
    Engine->>Engine: evaluate_quotes_at_simulated_time()
```

---

## 2. Lock-Free Circular Ring Buffer Flow

```mermaid
graph TD
    Push[push(item)] --> Check{is_full()?}
    Check -->|Yes| AdvanceHead[Advance Head & Overwrite Oldest]
    Check -->|No| IncCount[Increment Count]
    AdvanceHead --> Store[buffer[tail] = Some(item)]
    IncCount --> Store
    Store --> AdvanceTail[tail = (tail + 1) % capacity]
```
