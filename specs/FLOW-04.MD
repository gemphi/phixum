# FLOW-04 · Model → Execution Order Semantics

**Value Pair**: `phixum-model` ↔ `phixum-execution`
**Adapter Code**: `FLOW-04`
**Intent**: Ensure the `OrderManager` consumes structural order types identical to upstream valuation logic.

## Overview
`phixum-execution` references `OrderRequest`, `FillEvent`, and `InstrumentId` from `phixum-model`. This prevents mismatched enums when routing orders to matching cores or external venues.

## Communication Diagram
```
[TREE-ROOT :: phixum-model]
             │  (ArcSwap<OrderSchema>)
             ▼
[Adapter::model::ExecutionContracts]
             │  (Binary canonical form → Struct)
             ▼
[phixum-execution::OrderManager]
```

## Adapter & Configuration Map
- Adapter: `model::execution::contract_bundle`
- Configuration Keys:
  - `order_precision`: decimal precision for price/size
  - `latency_budget_us`: microsecond SLA for order hydration
- Data Contract: `OrderRequest`, `OrderType`, `OrderSide`, `FillEvent`

## KLogic Pattern
Bridges `LBRAN-01` outputs with `RBRAN-01` enforcement, aligning the syntactic layer before risk gating. KLogic tags: `root.domain`, `execution.contract`, `latency.budget`.

## DevOps & Observability
- Prometheus histogram `order_contract_decode_seconds`
- Chaos test `execution-schema-hotreload` verifies live redeploys
- Terraform toggle `execution_contract_binary` selects canonical format (JSON vs Bincode)
