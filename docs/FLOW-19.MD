# FLOW-19 · Execution → gRPC Order Feed

**Value Pair**: `phixum-execution` ↔ `phixum-grpc`
**Adapter Code**: `FLOW-19`
**Intent**: Provide clients with real-time execution updates and fill notifications.

## Overview
`phixum-execution` streams order state transitions into `phixum-grpc` which exposes them through `/phixum.Execution/StreamOrders`. This keeps external systems synchronized with execution cores.

## Communication Diagram
```
[phixum-execution::ExecutionBroadcaster]
             │  (broadcast channel, capacity 4096)
             ▼
[Adapter::execution::GrpcOrderFeed]
             │  (tonic::Streaming<OrderFrame>)
             ▼
[phixum-grpc::execution::Service]
```

## Adapter & Configuration Map
- Adapter: `execution::grpc::order_feed`
- Configuration Keys:
  - `subscriber_limit`: max concurrent client streams
  - `heartbeat_interval_ms`: keepalive frequency
- Data Contract: `OrderFrame`, `FillReport`, `Heartbeat`

## KLogic Pattern
Extends the execution branch to the presentation layer. KLogic tags: `execution.grpc`, `order.stream`, `tonic.broadcast`.

## DevOps & Observability
- Prometheus gauge `execution_grpc_clients`
- Alert when heartbeats missed twice consecutively
- Terraform variable `grpc_execution_replicas`
