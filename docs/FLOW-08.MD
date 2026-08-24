# FLOW-08 · Pricing → gRPC Analytics Stream

**Value Pair**: `phixum-pricing` ↔ `phixum-grpc`
**Adapter Code**: `FLOW-08`
**Intent**: Expose curated pricing analytics to external clients with type-safe protobuf streams.

## Overview
`phixum-pricing` pushes normalized greeks, implied vol stats, and calibrations into `phixum-grpc` service handlers. Streams stay back-pressure aware through tonic.

## Communication Diagram
```
[phixum-pricing::AnalyticsEmitter]
             │  (Tokio broadcast, capacity 2048)
             ▼
[Adapter::pricing::GrpcMetrics]
             │  (tonic::Streaming<AnalyticsFrame>)
             ▼
[phixum-grpc::analytics::Service]
```

## Adapter & Configuration Map
- Adapter: `pricing::grpc::analytics_feed`
- Configuration Keys:
  - `stream_id`: mapping to gRPC route `/phixum.Analytics/Stream`
  - `lag_budget_ms`: soft limit for subscriber lag
- Data Contract: `AnalyticsFrame`, `VolSurfaceDigest`, `GreeksRow`

## KLogic Pattern
Connects analytic value pairs to external observation surfaces. KLogic tags: `pricing.grpc`, `analytics.stream`, `tonic.broadcast`.

## DevOps & Observability
- Prometheus gauge `grpc_analytics_subscribers`
- Loki logs track rebalance events when lag budget exceeded
- Terraform input `grpc_analytics_replicas` scales service pods
