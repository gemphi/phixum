# FLOW-18 · Execution → Persistence Trade Journal

**Value Pair**: `phixum-execution` ↔ `phixum-persistence`
**Adapter Code**: `FLOW-18`
**Intent**: Commit fills, cancels, and order lifecycle transitions into the durable journal.

## Overview
`phixum-execution` produces a linear stream of execution events. `phixum-persistence` records them using the three-phase commit log to guarantee crash safety and replay parity.

## Communication Diagram
```
[phixum-execution::OrderManager]
             │  (bounded mpsc, capacity 2048)
             ▼
[Adapter::execution::PersistenceJournal]
             │  (3PC writer + checksum)
             ▼
[phixum-persistence::TradeJournal]
```

## Adapter & Configuration Map
- Adapter: `execution::persistence::journal_sink`
- Configuration Keys:
  - `journal_segment_size`: number of events per hot segment
  - `checksum_kind`: `blake3` or `sha256`
- Data Contract: `ExecutionEvent`, `FillEvent`, `CancelEvent`

## KLogic Pattern
Forms the backbone of the right branch’s durability story. KLogic tags: `execution.journal`, `persistence.3pc`, `checksum.linear`.

## DevOps & Observability
- Prometheus histogram `trade_journal_commit_ms`
- Alert if backlog exceeds 25% of queue capacity
- Terraform var `persistence_journal_replication`
