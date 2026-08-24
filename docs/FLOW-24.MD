# FLOW-24 · Deribit → Research Latency Probe

**Value Pair**: `phixum-deribit` ↔ `phixum-research`
**Adapter Code**: `FLOW-24`
**Intent**: Measure exchange round-trip latencies and deliver them to research tooling for slippage modelling.

## Overview
`phixum-deribit` timestamps request/response legs. `phixum-research` consumes the metrics to build latency-adjusted pricing scenarios and to calibrate spread cushions.

## Communication Diagram
```
[phixum-deribit::LatencyTracker]
             │  (oneshot metrics stream)
             ▼
[Adapter::deribit::ResearchLatency]
             │  (Parquet fold + summary)
             ▼
[phixum-research::LatencyLab]
```

## Adapter & Configuration Map
- Adapter: `deribit::research::latency_feed`
- Configuration Keys:
  - `percentile_targets`: {p50, p95, p99}
  - `scenario_tags`: identifier for scenario grouping
- Data Contract: `LatencySample`, `ScenarioTag`

## KLogic Pattern
Supports research’s capability to mirror production microstructure. KLogic tags: `deribit.research`, `latency.sample`, `scenario.tag`.

## DevOps & Observability
- Prometheus summary `deribit_roundtrip_latency_seconds`
- Airflow job `latency-lab-daily` curates aggregated datasets
- Terraform var `research_latency_bucket`
