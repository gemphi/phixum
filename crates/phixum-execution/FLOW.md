# `phixum-execution` — Order Execution & In-Flight Lifecycle Flow (`FLOW.md`)

This document details order submission lifecycles, matching core mechanics, and in-flight timeout alarm protocols within `phixum-execution`.

---

## 1. Monotonic Order State Machine Flow

```
              +-----------------------------------+
              |              New                  |
              | • Created by Strategy or Quoter   |
              +-----------------------------------+
                                │
                                │  submit_order(OrderRequest)
                                ▼
              +-----------------------------------+
              |           Submitted               |
              | • Dispatched to Venue WSS Channel |
              | • Registered with InflightTracker |
              +-----------------------------------+
                                │
          +---------------------+---------------------+
          │                                           │
          │ (Partial Match Event)                     │ (Immediate Total Match)
          ▼                                           ▼
  +-----------------------+                   +-----------------------+
  |    PartiallyFilled    |                   |        Filled         |
  | • Update Cumulative   |                   | • Order Complete      |
  |   Filled Quantity     |                   | • Finalize Collateral |
  +-----------------------+                   +-----------------------+
          │                                           ▲
          │ (Remaining Quantity Filled)               │
          +-------------------------------------------+
```

---

## 2. In-Flight Order Tracking & 500ms Timeout Flow

```
   [ OrderManager Submits Order to Exchange Gateway ]
                            │
                            ▼
   +----------------------------------------------------+
   | Step 1: Register in InflightTracker                |
   | • Store ClientOrderId (UUID / Nanosecond Nonce)    |
   | • Record Dispatch Timestamp t_0                    |
   | • Set Timeout Deadline t_expire = t_0 + 500ms      |
   +----------------------------------------------------+
                            │
             +--------------┴--------------+
             │                             │
    [ Venue ACK < 500ms ]         [ No Response > 500ms ]
             │                             │
             ▼                             ▼
  +----------------------+      +----------------------+
  | Remove from Tracker  |      | Trigger Timeout Alarm|
  | Proceed to In-Flight |      | • Flag Order as Stale|
  | Fill Monitoring      |      | • Dispatch Emergency |
  +----------------------+      |   Cancellation Frame |
                                +----------------------+
```
