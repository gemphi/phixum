# FLOW-10 · Strategy → Execution Order Stream

**Value Pair**: `phixum-strategy` ↔ `phixum-execution`
**Adapter Code**: `FLOW-10`
**Intent**: Deliver risk-approved orders into the matching and routing core with deterministic sequencing.

## Overview
After clearing risk, `phixum-strategy` forwards orders to `phixum-execution`. The `OrderManager` consumes a FIFO stream, applies matching policies, and forwards partially filled states back to strategy when required.

## Communication Diagram
```
[phixum-strategy::OrderDispatch]
             │  (crossbeam SPSC, capacity 4096)
             ▼
[Adapter::strategy::ExecutionIngress]
             │  (sequence_id modulo arithmetic)
             ▼
[phixum-execution::OrderManager]
```

## Adapter & Configuration Map
- Adapter: `strategy::execution::order_pipe`
- Configuration Keys:
  - `sequence_wrap`: 2^32 wrap semantics for modulo arithmetic
  - `fill_feedback`: enable optional fill echo back to strategy
- Data Contract: `OrderRequest`, `SequenceId`, `FillEvent`

## KLogic Pattern
Occupies the central trunk bridging decision logic to the actuation layer. KLogic tags: `strategy.execution`, `sequence.fifo`, `matching.core`.

## DevOps & Observability
- Prometheus histogram `execution_order_latency_us`
- Grafana panel “SPSC Utilization” from crossbeam metrics
- Terraform var `execution_order_queue_capacity`
