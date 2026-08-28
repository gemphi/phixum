# Tokio Task Topology (`TASK.MD`)

Explicitly details the asynchronous runtime task tree, pinning strategies, and scheduling priorities.

## Async Task Scheduling Tree

```
              [Tokio Runtime Scheduler]
                         │
        ┌────────────────┴────────────────┐
        ▼                                 ▼
 [High-Priority Nodes]             [Low-Priority Nodes]
  ├── WS Data (Core 0)              ├── gRPC Push (Shared)
  └── Quote Engine (Core 1)         └── SQLx Postgres (Shared)
```

## Task Specifications

| Task Identifier | Core Allocation | Priority | Channel Bounds |
| :--- | :--- | :--- | :--- |
| **`ws_feed`** | Pinned to Core 0 | Emergency / Critical | SPSC (4096) |
| **`quote_loop`** | Pinned to Core 1 | High / Immediate | SPSC (4096) |
| **`risk_gate`** | Multi-threaded | High / Immediate | Synchronous |
| **`grpc_stream`** | Unpinned | Low / Cooperative | Broadcast (100) |
| **`db_wal`** | Unpinned | Low / Cooperative | MPSC (1000) |
