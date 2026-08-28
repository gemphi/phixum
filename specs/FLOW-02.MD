# FLOW-02 · Model → Risk Limit Seeding

**Value Pair**: `phixum-model` ↔ `phixum-risk`
**Adapter Code**: `FLOW-02`
**Intent**: Guarantee that all risk checks use the exact same payoff vocabulary and exposure dimensions as the pricing layer.

## Overview
`phixum-risk` hydrates its `RiskLimits` and `PositionTracker` using canonical instruments and Greeks tensors defined in `phixum-model`. This avoids drift between valuation math and limit enforcement.

## Communication Diagram
```
[TREE-ROOT :: phixum-model]
             │  (ArcSwap<PortfolioSchema>)
             ▼
[Adapter::model::RiskFrame]
             │  (Serde JSON → Struct)
             ▼
[phixum-risk::RiskGateway]
```

## Adapter & Configuration Map
- Adapter: `model::risk::limit_manifest`
- Configuration Keys:
  - `limit_profile`: production, simulation, or chaos
  - `exposure_basis`: `delta`, `gamma`, `vega`, `theta`
- Data Contract: `PortfolioGreeks`, `RiskLimitSpec`, `InstrumentId`

## KLogic Pattern
Sits within `RBRAN-01` as the mirror of Flow-01, aligning right-branch enforcement with left-branch valuation. KLogic tags: `root.domain`, `risk.envelope`, `snapshots.lockfree`.

## DevOps & Observability
- Prometheus counter `risk_limit_snapshot_reload_total`
- Alert: snapshot older than 500 ms triggers PagerDuty “Risk Drift”
- Terraform variable `risk_limit_profile` controls environment override
