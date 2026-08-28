# FLOW-17 · Execution → Deribit Venue Adapter

**Value Pair**: `phixum-execution` ↔ `phixum-deribit`
**Adapter Code**: `FLOW-17`
**Intent**: Translate internal order lifecycle events into Deribit JSON-RPC payloads.

## Overview
`phixum-execution` requests order placement, cancel, and amend operations through the `phixum-deribit` adapter. The adapter handles authentication, idempotency, and error normalization.

## Communication Diagram
```
[phixum-execution::OrderManager]
             │  (InfallibleMutex<DeribitClient>)
             ▼
[Adapter::execution::DeribitBridge]
             │  (JSON-RPC v2 → WS frame)
             ▼
[phixum-deribit::ExchangeClient]
```

## Adapter & Configuration Map
- Adapter: `execution::deribit::jsonrpc`
- Configuration Keys:
  - `session_affinity`: hashed by instrument
  - `retry_backoff_ms`: deterministic exponential schedule
- Data Contract: `DeribitOrderPayload`, `ExecutionReport`, `ErrorFrame`

## KLogic Pattern
Resides on the right branch, bridging internal state machines to external venues. KLogic tags: `execution.adapter`, `deribit.rpc`, `session.affinity`.

## DevOps & Observability
- Prometheus counter `deribit_order_submit_total`
- Loki stream `deribit-retry` for error triage
- Terraform variable `deribit_ws_endpoint`
