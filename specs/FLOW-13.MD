# FLOW-13 · Risk → Execution Gate Approval

**Value Pair**: `phixum-risk` ↔ `phixum-execution`
**Adapter Code**: `FLOW-13`
**Intent**: Transfer validated collateral handles and limit state into the execution core for order placement.

## Overview
Once an order passes the `RiskGateway`, `phixum-risk` hands back a scoped `CollateralResource`. `phixum-execution` must present that token to proceed, ensuring linear ownership of margin.

## Communication Diagram
```
[phixum-risk::RiskGateway]
             │  (CollateralResource)
             ▼
[Adapter::risk::ExecutionGrant]
             │  (zero-copy move)
             ▼
[phixum-execution::OrderManager]
```

## Adapter & Configuration Map
- Adapter: `risk::execution::collateral_pass`
- Configuration Keys:
  - `collateral_pool`: namespace of collateral bucket
  - `timeout_ms`: validity window before grant expires
- Data Contract: `CollateralResource`, `OrderRequestId`

## KLogic Pattern
Locks together risk control with actuation on the `RBRAN-01` trunk. KLogic tags: `risk.execution`, `collateral.linear`, `grant.timeout`.

## DevOps & Observability
- Prometheus gauge `collateral_inflight_usd`
- Alert when grant timeout rate exceeds 2%
- Terraform variable `execution_collateral_pool`
