# FLOW-03 · Model → Strategy Signal Vocabulary

**Value Pair**: `phixum-model` ↔ `phixum-strategy`
**Adapter Code**: `FLOW-03`
**Intent**: Align tactical playbooks with canonical instruments and expiry math to keep alpha logic deterministic.

## Overview
`phixum-strategy` derives all strategy parameter schemas (`StrategyParams`, hedging ladders, expiry partitions) from model-owned taxonomies. This gives deterministic IDs for every playbook.

## Communication Diagram
```
[TREE-ROOT :: phixum-model]
             │  (ArcSwap<StrategySchema>)
             ▼
[Adapter::model::StrategyLexicon]
             │  (Serde YAML → Struct)
             ▼
[phixum-strategy::StrategySupervisor]
```

## Adapter & Configuration Map
- Adapter: `model::strategy::lexicon`
- Configuration Keys:
  - `playbook_id`: selects the tree leaf for a desk
  - `hedge_window_ns`: Nanosecond guardrail for reactive hedges
- Data Contract: `StrategyParams`, `InstrumentId`, `HedgeDecision`

## KLogic Pattern
Occupies `LBRAN-01` mid-level, providing textual logic to the quoting branch. KLogic tags: `root.domain`, `strategy.lexicon`, `hedge.window`.

## DevOps & Observability
- Prometheus gauge `strategy_param_version`
- GitOps pipeline verifies YAML schema via CI check `strategy-lexicon-validate`
- Grafana table: “Strategy Param Drift” comparing cluster versions
