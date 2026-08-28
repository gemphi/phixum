# FLOW-09 · Strategy → Risk Pre-Trade Check

**Value Pair**: `phixum-strategy` ↔ `phixum-risk`
**Adapter Code**: `FLOW-09`
**Intent**: Route newly generated `OrderRequest` values through the `RiskGateway` before execution.

## Overview
`phixum-strategy` emits quote-driven orders. Each order is sent to `phixum-risk` over a bounded channel where the gateway validates exposures, collateral, and throttles according to branch policy.

## Communication Diagram
```
[phixum-strategy::QuoteEngine]
             │  (Tokio mpsc, capacity 512)
             ▼
[Adapter::strategy::RiskEnvelope]
             │  (RiskGateway::validate_order)
             ▼
[phixum-risk::RiskGateway]
```

## Adapter & Configuration Map
- Adapter: `strategy::risk::order_validation`
- Configuration Keys:
  - `queue_capacity`: derived from desk’s throughput profile
  - `collateral_profile`: `isolated` or `cross`
- Data Contract: `OrderRequest`, `CollateralResource`, `RiskRejection`

## KLogic Pattern
Defines the seam between tactical and regulatory value pairs under `RBRAN-01`. KLogic tags: `strategy.order`, `risk.gateway`, `mpsc.linear`.

## DevOps & Observability
- Prometheus counter `risk_validations_total`
- Alert when rejection ratio > 5% over 1 minute
- Terraform toggle `risk_gateway_collateral_mode`
