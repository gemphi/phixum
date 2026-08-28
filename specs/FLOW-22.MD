# FLOW-22 · Deribit → Persistence Raw Log

**Value Pair**: `phixum-deribit` ↔ `phixum-persistence`
**Adapter Code**: `FLOW-22`
**Intent**: Persist normalized market data and connection events for audit and replay.

## Overview
`phixum-deribit` streams inbound ticks and order book deltas to `phixum-persistence`. The durability layer stores them with checksum validation to guarantee reproducibility.

## Communication Diagram
```
[phixum-deribit::EventRecorder]
             │  (bounded mpsc, capacity 4096)
             ▼
[Adapter::deribit::PersistenceRawLog]
             │  (3PC + blake3 checksum)
             ▼
[phixum-persistence::MarketDataLedger]
```

## Adapter & Configuration Map
- Adapter: `deribit::persistence::raw_log`
- Configuration Keys:
  - `segment_duration_ms`: log rotation frequency
  - `compression`: {zstd, gzip}
- Data Contract: `RawTick`, `WsLifecycleEvent`

## KLogic Pattern
Keeps ingest knowledge available for research and compliance. KLogic tags: `deribit.persistence`, `raw.log`, `checksum.audit`.

## DevOps & Observability
- Prometheus histogram `marketdata_commit_latency_ms`
- Alert when backlog grows beyond 50%
- Terraform variable `persistence_marketdata_replication`
