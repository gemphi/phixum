# `phixum-core` Data Flow (`FLOW.md`)

Pictorial architecture and data flow for primitive lifecycles and fixed-precision conversions.

---

## Component Lifecycle State Machine

```mermaid
stateDiagram-v2
    [*] --> Uninitialized
    Uninitialized --> Starting: start()
    Starting --> Running: initialize_resources()
    Running --> Stopping: stop() / SIGINT
    Stopping --> Stopped: flush_wal_and_disconnect()
    Running --> Faulted: unrecoverable_panic()
    Faulted --> Stopped: emergency_release()
    Stopped --> [*]
```

---

## Price & Quantity Calculation Flow

```mermaid
graph LR
    P[Price: raw f64, precision u8] --> Mult{multiply_qty()}
    Q[Quantity: raw f64, precision u8] --> Mult
    Mult --> Res[Notional Price: scaled & precision-clamped]
```
