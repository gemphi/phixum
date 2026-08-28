# FLOW-01 · Model → Pricing Snapshot Relay

**Value Pair**: `phixum-model` ↔ `phixum-pricing`
**Adapter Code**: `FLOW-01`
**Intent**: Expose canonical option instruments to the pricing calibrators without breaking the single-tree lineage.

## Overview
`phixum-model` owns immutable instrument schemas, calendar math, and payoff semantics. `phixum-pricing` loads those definitions through strongly typed adapters so every pricing kernel works with verified, zero-copy data.

## Communication Diagram
```
[TREE-ROOT :: phixum-model]
             │  (ArcSwap<InstrumentBook>)
             ▼
[Adapter::model::PricingInstruments]
             │  (Serde JSON → Struct)
             ▼
[phixum-pricing::VolSurfaceCalibrator]
```

## Adapter & Configuration Map
- Adapter: `model::pricing::instrument_snapshot`
- Configuration Keys:
  - `curve_set`: selects underlying curve bundle (spot, forward, discount)
  - `snapshot_ttl_ms`: enforces freshness threshold for reuse
- Data Contract: `InstrumentId`, `OptionSpec`, and `CalendarRule` from `phixum-model`

## KLogic Pattern
Within `TREE->{LBRAN-01}`, this flow anchors the left branch by feeding pure resource definitions into the pricing calculators. KLogic tags: `root.domain`, `pricing.bootstrap`, `snapshots.linear`.

## DevOps & Observability
- Prometheus gauge `model_snapshot_age_seconds`
- Grafana panel: “Model → Pricing TTL” in the LBRAN dashboard
- Terraform variable `pricing_model_snapshot_bucket` ties storage location to environment
