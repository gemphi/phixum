# FLOW-30 · Network → Persistence Replay Buffer

**Value Pair**: `phixum-network` ↔ `phixum-persistence`
**Adapter Code**: `FLOW-30`
**Intent**: Capture network broadcast traffic for deterministic replay and disaster recovery.

## Overview
`phixum-network` pipes broadcast streams into `phixum-persistence` which stores them as replay buffers. Each channel is versioned to match codec upgrades.

## Communication Diagram
```
[phixum-network::BroadcastHub]
             │  (stream tap)
             ▼
[Adapter::network::PersistenceReplay]
             │  (chunked WAL)
             ▼
[phixum-persistence::ReplayStore]
```

## Adapter & Configuration Map
- Adapter: `network::persistence::replay_tap`
- Configuration Keys:
  - `channel_id`: unique identifier per broadcast bus
  - `wal_segment_bytes`: size of write-ahead log segments
- Data Contract: `ReplayChunk`, `CodecVersion`, `Timestamp`

## KLogic Pattern
Ensures transport knowledge is recoverable during incidents. KLogic tags: `network.replay`, `persistence.wal`, `codec.version`.

## DevOps & Observability
- Prometheus histogram `replay_write_latency_ms`
- Alert when WAL backlog > 3 segments
- Terraform variable `replay_store_retention_days`
