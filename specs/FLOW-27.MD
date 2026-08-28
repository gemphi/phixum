# FLOW-27 · Node → Observability Stack

**Value Pair**: `phixum-node` ↔ DevOps Observability (Prometheus/Loki/Grafana)
**Adapter Code**: `FLOW-27`
**Intent**: Export runtime metrics and structured logs from the supervisor tree into the observability stack.

## Overview
`phixum-node` aggregates task telemetry and exposes it via Prometheus exporters plus structured log sinks. DevOps uses these feeds to maintain SLOs.

## Communication Diagram
```
[phixum-node::RuntimeSupervisor]
             │  (metrics/log emitters)
             ▼
[Adapter::node::ObservabilityBridge]
             │  (Prometheus exporter + Loki HTTP push)
             ▼
[DevOps Stack :: Prometheus / Loki / Grafana]
```

## Adapter & Configuration Map
- Adapter: `node::observability::bridge`
- Configuration Keys:
  - `metrics_namespace`: e.g., `phixum`
  - `log_label_map`: enriches Loki labels with task metadata
- Data Contract: `MetricSample`, `StructuredLog`

## KLogic Pattern
Extends the tree to operational knowledge bases. KLogic tags: `node.observability`, `prometheus.exporter`, `loki.logs`.

## DevOps & Observability
- Prometheus endpoint `/metrics` served by node
- Loki push endpoint configured via Terraform `observability_loki_url`
- Grafana dashboards `Runtime Health` & `Task Restarts`
