# FLOW-15 · Risk → gRPC Risk Dashboard

**Value Pair**: `phixum-risk` ↔ `phixum-grpc`
**Adapter Code**: `FLOW-15`
**Intent**: Publish live risk envelopes and rejection metrics to operator dashboards.

## Overview
`phixum-risk` produces periodic snapshots summarizing greeks envelopes and rejection counters. `phixum-grpc` exposes these through the `/phixum.Risk/StreamStatus` endpoint.

## Communication Diagram
```
[phixum-risk::RiskGateway]
             │  (async_stream::interval)
             ▼
[Adapter::risk::GrpcEnvelope]
             │  (tonic::Streaming<RiskFrame>)
             ▼
[phixum-grpc::risk::Service]
```

## Adapter & Configuration Map
- Adapter: `risk::grpc::envelope_feed`
- Configuration Keys:
  - `publish_interval_ms`: default 250ms
  - `squad_label`: mapping to engineering on-call squads
- Data Contract: `RiskFrame`, `RejectionBreakdown`, `Threshold`

## KLogic Pattern
Creates the observability leaf for the risk branch, bridging systems knowledge to human operators. KLogic tags: `risk.grpc`, `envelope.stream`, `ops.dashboard`.

## DevOps & Observability
- Prometheus gauge `risk_rejection_ratio`
- Alerting rule “Risk Rejection Spike >3%”
- Terraform variable `grpc_risk_replica_count`
