# Network Task Topology & Scheduling (`TASK.md`)

This document details the async task topology and scheduling policies of the `phixum-deribit` crate.

---

## 1. Thread Pinning & Core Allocation

To eliminate thread contention and scheduling latency on our critical market data ingest path, task allocations are strictly pinned:

```
[Incoming Market Stream] ➔ Pinned Task (Core 0) ➔ [SPSC EventBus] ➔ Pinned Task (Core 1)
```

* **Core 0 Pinning**: The `ws_feed` task (managing WebSocket connectivity, packet decoding, and frame processing) is pinned directly to Thread Core 0. This isolates network processing from general CPU-bound math calculations.
* **Cooperative Scheduling**: REST API calls (for contract fetching and account reviews) run as cooperative async tasks on the general multi-threaded Tokio pool, avoiding any thread-blocking on Core 0.

---

## 2. Task Specifications

* **Execution Priority**: The `ws_feed` socket stream operates with Critical/Emergency priority, ensuring that network packets are consumed from kernel buffers immediately to prevent buffer bloat.
* **Channel Bounds**: Outbound connection states feed into the SPSC event queue with a strict 4096 boundary. This provides backpressure and automatically drops stale ticks if downstream consumers block.
