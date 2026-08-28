# FLOW-31 · Research → Strategy Alpha Injection

**Value Pair**: `phixum-research` ↔ `phixum-strategy`
**Adapter Code**: `FLOW-31`
**Intent**: Promote vetted research signals into live strategy playbooks under strict gating.

## Overview
`phixum-research` generates alpha signals through replay experiments. Once approved, they are promoted via an adapter that injects signals into `StrategyParams` with version-controlled toggles.

## Communication Diagram
```
[phixum-research::AlphaPublisher]
             │  (GitOps artifact + broadcast)
             ▼
[Adapter::research::StrategyAlpha]
             │  (StrategyParams overlay)
             ▼
[phixum-strategy::StrategySupervisor]
```

## Adapter & Configuration Map
- Adapter: `research::strategy::alpha_overlay`
- Configuration Keys:
  - `alpha_id`: unique identifier for the signal
  - `rollout_mode`: {shadow, partial, full}
- Data Contract: `AlphaSignal`, `StrategyParams`, `ActivationWindow`

## KLogic Pattern
Links research knowledge to production tactics while preserving the single-tree guardrails. KLogic tags: `research.alpha`, `strategy.overlay`, `rollout.control`.

## DevOps & Observability
- Prometheus gauge `alpha_activation_count`
- GitOps check `alpha-overlay-validate`
- Terraform variable `strategy_alpha_s3_prefix`
