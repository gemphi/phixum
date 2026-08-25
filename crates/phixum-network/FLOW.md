# `phixum-network` - SPSC Event Bus & Infallible Lock Poisoning Flow (`FLOW.md`)

This document details bounded priority message queues, zero-allocation ring buffers, and fail-fast poison lock error handling within `phixum-network`.

---

## 1. Event Bus Priority Routing & Thread Core Pinning

```
   [ Inbound Events: MarketDataTick, FillEvent, GreeksUpdate, Telemetry ]
                                     │
                                     ▼
   +--------------------------------------------------------------------+
   | Step 1: Ingress into Lock-Free Priority Queue                      |
   +--------------------------------------------------------------------+
                                     │
         +---------------------------+---------------------------+
         |                           |                           |
         ▼                           ▼                           ▼
  +--------------+            +--------------+            +--------------+
  |  Priority 0  |            |  Priority 1  |            |  Priority 2  |
  | High Priority|            | Standard Quoting|         | Background   |
  | • Venue Fills|            | • Spot Updates  |         | • WAL Flush  |
  | • Risk Alerts|            | • Quote Ticks   |         | • Telemetry  |
  +--------------+            +--------------+            +--------------+
         │                           │                           │
         ▼                           ▼                           ▼
  [ Thread Core 0 ]           [ Thread Core 1 ]           [ Worker Pool ]
  (Fast Ingress)              (Quoting Engine)            (Disk I/O)
```

---

## 2. Infallible Lock Poisoning & Fail-Fast Panic Flow

```
   [ Thread A enters critical section: InfallibleMutex::lock() ]
                                 │
                                 ▼
   +------------------------------------------------------------+
   | Thread A encounters fatal panic (e.g., hardware assertion) |
   +------------------------------------------------------------+
                                 │
                                 ▼
   +------------------------------------------------------------+
   | Mutex is marked POISONED by Rust Runtime                   |
   +------------------------------------------------------------+
                                 │
                                 ▼
   [ Thread B attempts access: state.lock() ]
                                 │
                                 ▼
   +------------------------------------------------------------+
   | InfallibleMutex detects PoisonError                        |
   | • Rejects corrupt dirty memory read                        |
   | • Triggers instantaneous panic!("InfallibleMutex poisoned")|
   | • Causes fail-fast process termination                     |
   +------------------------------------------------------------+
                                 │
                                 ▼
   [ Emergency Recovery: Supervisor Node Restarts Process Cleanly ]
```
