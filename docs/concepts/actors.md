# Actor Model & Component Lifecycles

PHIXUM coordinates internal components via asynchronous message-passing actors that progress through strictly defined, deterministic lifecycle state transitions.

---

## 1. Lifecycle State Machine

```
              +---------------------+
              |    Uninitialized    |
              +---------------------+
                         │
                         │  start()
                         ▼
              +---------------------+
              |      Starting       |
              | • Init channels     |
              | • Bind CPU core     |
              +---------------------+
                         │
                         ▼
              +---------------------+
              |       Running       |
              | • Continuous quoting|
              | • Event processing  |
              +---------------------+
                         │
         +---------------+---------------+
         │                               │
         │ stop() / SIGINT               │ Panic / Unrecoverable Error
         ▼                               ▼
  +--------------+               +---------------+
  |   Stopping   |               |    Faulted    |
  | • Flush WAL  |               | • Lock poison |
  | • Cancel ords|               | • Fail fast   |
  +--------------+               +---------------+
         │                               │
         +---------------+---------------+
                         │
                         ▼
              +---------------------+
              |       Stopped       |
              +---------------------+
```

---

## 2. Invariant Guarantees

1. **Deterministic Start/Stop Order**: Components start in dependency order (Clocks $\to$ Feeds $\to$ Risk $\to$ Strategy $\to$ Execution) and stop in reverse order.
2. **Supervisor Fast-Fail**: If an unrecoverable panic occurs in any actor, the actor transitions to `Faulted`, triggering supervisor recovery rather than running in a degraded state.
