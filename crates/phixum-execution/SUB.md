# Execution Event Subscriptions (`SUB.md`)

This document maps how the `phixum-execution` module integrates with incoming trading signals and private client feeds to manage the order lifecycle.

---

## 1. Execution Event Subscriptions

The execution engine subscribes to private, client-level events to drive matching and reconciliation:

* **`OrderRequest` Channels**: Subscribes to the central strategy execution feed, ingesting newly generated limit/market orders immediately.
* **`WebSocket Private Updates`**: Listens for private, authenticated exchange streams including `user.orders` and `user.trades` to capture remote execution events.
* **Local Matching Ticks**: Consumes in-memory trade results from the local paper-trading or sandbox environments.

---

## 2. Inbound/Outbound Propagation

If an order status changes (e.g. filled, cancelled, or rejected):
```
[Order Transition] ➔ [Emit FillEvent / OrderStatus] ➔ [Postgres Persistence Node] ➔ [gRPC Streams]
```

* **`FillEvent` Broadcast**: Dispatches detailed trade execution details immediately to database persistence loops (staging WALs) and risk calculators.
* **gRPC Streaming Streams**: Feeds the streaming push pipelines, pushing updated position states to remote client dashboards.
