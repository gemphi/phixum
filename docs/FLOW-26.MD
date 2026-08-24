# FLOW-26 · Node → ML Drift Alerts

**Value Pair**: `phixum-node` ↔ `phixum-ml`
**Adapter Code**: `FLOW-26`
**Intent**: Relay model drift summaries produced by ML into the orchestrator for automated mitigation.

## Overview
`phixum-ml` publishes drift metrics. `phixum-node` consumes them to scale down strategy risk or to initiate model retraining workflows.

## Communication Diagram
```
[phixum-ml::DriftMonitor]
             │  (broadcast + REST webhook)
             ▼
[Adapter::node::MlDriftHook]
             │  (RuntimeSupervisor::apply_policy)
             ▼
[phixum-node::RuntimeSupervisor]
```

## Adapter & Configuration Map
- Adapter: `node::ml::drift_alert`
- Configuration Keys:
  - `drift_threshold`: z-score threshold for mitigation
  - `policy_action`: {reduce_size, pause_strategy, escalate}
- Data Contract: `DriftAlert`, `PolicyAction`

## KLogic Pattern
Closes the feedback loop between analytical monitoring and operations. KLogic tags: `ml.drift`, `node.policy`, `feedback.loop`.

## DevOps & Observability
- Prometheus gauge `ml_drift_score`
- Alert `MLDriftCritical` triggers Slack + PagerDuty
- Terraform variable `ml_drift_webhook`
