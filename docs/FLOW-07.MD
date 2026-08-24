# FLOW-07 · Pricing → Research Replay

**Value Pair**: `phixum-pricing` ↔ `phixum-research`
**Adapter Code**: `FLOW-07`
**Intent**: Allow the research crate to replay historical pricing states for hypothesis testing and stress experiments.

## Overview
`phixum-research` consumes pricing outputs through a replayable log exported by `phixum-pricing`. Researchers can fork deterministic scenarios using the same calibration code from production.

## Communication Diagram
```
[phixum-pricing::ReplayWriter]
             │  (Three-phase commit)
             ▼
[Adapter::pricing::ResearchSnapshot]
             │  (Parquet rollup)
             ▼
[phixum-research::ScenarioLab]
```

## Adapter & Configuration Map
- Adapter: `pricing::research::snapshot_rollup`
- Configuration Keys:
  - `commit_lag_blocks`: hot/cold retention split
  - `scenario_seed`: reproducible scenario identifier
- Data Contract: `PricingSnapshot`, `ScenarioDescriptor`

## KLogic Pattern
Extends the knowledge tree lateral branch for quantitative audits. KLogic tags: `pricing.research`, `replay.deterministic`, `commit.3pc`.

## DevOps & Observability
- Prometheus counter `pricing_replay_commit_total`
- Airflow DAG `pricing-replay-rotate` archives cold blocks nightly
- Terraform variable `research_parquet_bucket` selects storage backend
