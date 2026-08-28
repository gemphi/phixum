# FLOW-20 · Execution → Node Health Feedback

**Value Pair**: `phixum-execution` ↔ `phixum-node`
**Adapter Code**: `FLOW-20`
**Intent**: Feed execution health metrics to the runtime supervisor for load shedding and restart logic.

## Overview
`phixum-execution` publishes queue depth, latency histograms, and matching status. `phixum-node` consumes these signals to adjust task priorities or trigger warm failovers.

## Communication Diagram
```
[phixum-execution::HealthEmitter]
             │  (metrics channel)
             ▼
[Adapter::execution::NodeTelemetry]
             │  (RuntimeSupervisor::ingest_health)
             ▼
[phixum-node::RuntimeSupervisor]
```

## Adapter & Configuration Map
- Adapter: `execution::node::health_feed`
- Configuration Keys:
  - `latency_threshold_us`: escalate when latency above threshold
  - `queue_backlog_ratio`: ratio triggering throttling
- Data Contract: `ExecutionHealth`, `QueueDepth`, `LatencySample`

## KLogic Pattern
Binds execution health to orchestrator knowledge. KLogic tags: `execution.health`, `node.supervisor`, `telemetry.loop`.

## DevOps & Observability
- Prometheus gauge `execution_queue_depth`
- Alert `ExecutionLatencyCritical` integrates with PagerDuty
- Terraform variable `node_health_webhook`
