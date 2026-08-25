# `phixum-execution` — Low-Latency Order Execution Engine & In-Flight Tracker

`phixum-execution` manages the lifecycle of orders submitted to external trading venues (e.g. Deribit, Binance, Bybit) and local matching engines, providing sub-microsecond in-flight order tracking and timeout alarms.

---

## 1. Architectural Mission & Invariant Guarantees

When routing orders over unpredictable wide-area networks (WAN), exchange connections can drop packets or delay acknowledgments. `phixum-execution` tracks all in-flight orders, detects unacknowledged timeouts, coordinates order cancellations, and maintains state consistency across crashes using write-ahead logs (WAL).

```
       +-------------------------------------------------------+
       |             Inbound OrderRequest / Action             |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |             OrderManager Execution Engine             |
       |                                                       |
       |  • State Machine: New -> Submitted -> Filled/Cancelled|
       |  • InflightTracker: Track Request Nonce & Timestamp   |
       |  • MatchingCore: Local Memory Cross-Matching          |
       +-------------------------------------------------------+
                                  │
                 +----------------┴----------------+
                 │                                 │
                 ▼                                 ▼
   +---------------------------+     +---------------------------+
   |   Remote Exchange Gateway |     |    In-Flight Timeout      |
   |   • WebSocket Rapid Frame |     |    • Ack Latency > 500ms  |
   |   • HMAC Request Signing  |     |    • Emit Timeout Alarm   |
   |   • Execution ACK Parse   |     |    • Emergency Auto-Cancel|
   +---------------------------+     +---------------------------+
```

---

## 2. Order Lifecycle State Machine

Orders progress through well-defined, monotonic state transitions:

```
              +---------------------+
              |         New         |
              +---------------------+
                         │
                         │  Submit to Venue
                         ▼
              +---------------------+
              |      Submitted      |
              +---------------------+
                         │
         +---------------+---------------+
         │                               │
         │ (Partial Fill)                │ (Full Fill)
         ▼                               ▼
  +--------------+               +---------------+
  |PartiallyFill |               |    Filled     |
  +--------------+               +---------------+
         │                               │
         │ (Remaining Fill)              │ (Terminal)
         +------------------------------>+
```

---

## 3. In-Flight Tracking & Timeout Alarms

- **`InflightTracker`**: Every outbound order registers a client order ID and timestamp.
- **500ms Timeout Threshold**: If the remote venue fails to ACK an order within 500ms, the tracker flags the order as stale and dispatches an emergency cancellation frame.

---

## 4. Module Organization

```
phixum-execution
├── Cargo.toml
├── README.md
├── FLOW.md
└── src
    ├── lib.rs              # Execution re-exports and integration tests
    ├── order_manager.rs    # Order lifecycle coordination
    ├── matching_core.rs    # Local memory matching core
    ├── sandbox_client.rs   # Simulation execution client
    └── matching_engine/    # Commands and inflight tracking
```
