# FLOW-29 · Network → gRPC Streaming Hub

**Value Pair**: `phixum-network` ↔ `phixum-grpc`
**Adapter Code**: `FLOW-29`
**Intent**: Bridge internal broadcast buses to gRPC streaming services with consistent back-pressure logic.

## Overview
`phixum-network` manages shared broadcast hubs for quotes, orders, and risk events. `phixum-grpc` attaches these hubs to tonic streams, relaying them to clients.

## Communication Diagram
```
[phixum-network::BroadcastHub]
             │  (broadcast receiver)
             ▼
[Adapter::network::GrpcBridge]
             │  (tonic Stream + ack)
             ▼
[phixum-grpc::streaming::Service]
```

## Adapter & Configuration Map
- Adapter: `network::grpc::stream_bridge`
- Configuration Keys:
  - `stream_kind`: {quotes, orders, risk}
  - `backpressure_strategy`: {drop_oldest, block_writer}
- Data Contract: `QuoteUpdate`, `OrderFrame`, `RiskFrame`

## KLogic Pattern
Combines transport adapters with presentation endpoints. KLogic tags: `network.grpc`, `stream.bridge`, `backpressure.strategy`.

## DevOps & Observability
- Prometheus gauge `network_grpc_streams`
- Alert on sustained `backpressure_strategy=drop_oldest`
- Terraform variable `grpc_stream_bridge_replicas`
