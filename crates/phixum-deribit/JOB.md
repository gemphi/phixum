# Exchange Connectivity & Protocol Architecture (`JOB.md`)

Maps the specific network protocol targets, invariants, and responsibilities of **Role 09: Exchange Connectivity Specialist** within the `phixum-deribit` crate.

---

## 1. Targeted Role Invariants

* **Role 09: Exchange Connectivity Specialist**:
  * *Codebase Ownership*: `phixum-deribit` and associated venue gateway clients.
  * *Mastery Proofs*: Non-blocking asynchronous Deribit HTTP/WebSocket clients (`DeribitHttpClient`), JSON-RPC schema parsers, and automated session managers.

---

## 2. Daily Engineering Routine (Dailies)

```text
08:15 (Heartbeat Audit) ──► 11:30 (Rate-Limit Headroom Review) ──► 16:00 (WebSocket Resiliency Test)
```

* **08:15 - Gateway Heartbeat Audit**: Monitor WebSocket latency and packet drop rates across live exchange feeds.
* **11:30 - Rate-Limit Budgeting**: Verify token-bucket rate limiter parameters against venue API constraints.
* **16:00 - Reconnection Simulation**: Run chaos tests simulating network drops and verifying automatic re-subscription.

---

## 3. Core Crate Implementation Tasks

* **Non-Blocking Protocol Driver**: Implement robust REST and WebSocket drivers with connection pooling.
* **Schema Normalization**: Translate raw exchange messages into standardized `OrderRequest` and `FillEvent` types.
* **Resilient Reconnection**: Implement exponential backoff reconnection with state resynchronization.
