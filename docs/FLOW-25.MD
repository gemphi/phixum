# FLOW-25 · Node → gRPC Control Plane

**Value Pair**: `phixum-node` ↔ `phixum-grpc`
**Adapter Code**: `FLOW-25`
**Intent**: Allow external operators to control runtime actions (pause, resume, drain) through the gRPC interface.

## Overview
`phixum-node` exposes supervisor commands via `phixum-grpc`. Operators call endpoints to orchestrate runtime adjustments while maintaining the single-tree invariants.

## Communication Diagram
```
[phixum-node::RuntimeSupervisor]
             │  (SupervisorCommand)
             ▼
[Adapter::node::GrpcControl]
             │  (tonic service handlers)
             ▼
[phixum-grpc::control::Service]
```

## Adapter & Configuration Map
- Adapter: `node::grpc::control_plane`
- Configuration Keys:
  - `authorized_roles`: RBAC roles permitted to call control plane
  - `audit_topic`: optional Kafka audit stream
- Data Contract: `SupervisorCommand`, `ControlResponse`

## KLogic Pattern
Creates the governance interface for orchestrators. KLogic tags: `node.control`, `grpc.command`, `governance.rbac`.

## DevOps & Observability
- Prometheus counter `node_control_invocations_total`
- Alert for unauthorized attempts >0 per hour
- Terraform variable `grpc_control_plane_replicas`
