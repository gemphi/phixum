# FLOW-32 · ML → Strategy Tactical Overrides

**Value Pair**: `phixum-ml` ↔ `phixum-strategy`
**Adapter Code**: `FLOW-32`
**Intent**: Feed online ML inference outputs directly into tactical spread and size overrides.

## Overview
`phixum-ml` produces inference snapshots that include recommended spreads, inventory nudges, and volatility adjustments. `phixum-strategy` consumes them via a bounded channel and applies overrides when they pass confidence thresholds.

## Communication Diagram
```
[phixum-ml::InferenceEngine]
             │  (bounded mpsc, capacity 256)
             ▼
[Adapter::ml::StrategyOverride]
             │  (confidence gating)
             ▼
[phixum-strategy::QuoteEngine]
```

## Adapter & Configuration Map
- Adapter: `ml::strategy::override_stream`
- Configuration Keys:
  - `confidence_threshold`: min probability to apply override
  - `decay_window_ms`: how long overrides stay active
- Data Contract: `InferenceOverride`, `SpreadAdjust`, `InventoryNudge`

## KLogic Pattern
Completes the LBRAN feedback loop, enabling adaptive tactics. KLogic tags: `ml.inference`, `strategy.override`, `confidence.gating`.

## DevOps & Observability
- Prometheus counter `strategy_override_applied_total`
- Alert when overrides disabled for >5 min
- Terraform variable `ml_override_channel_capacity`
