# FLOW-28 · Node → Deployment Orchestrators

**Value Pair**: `phixum-node` ↔ DevOps Deployment (Kubernetes/Terraform)
**Adapter Code**: `FLOW-28`
**Intent**: Provide declarative hooks that let infrastructure orchestrators scale and roll out runtime nodes.

## Overview
`phixum-node` emits readiness endpoints and liveness semantics. Terraform + Kubernetes use these to manage rolling deployments, ensuring tasks hand off cleanly.

## Communication Diagram
```
[phixum-node::RuntimeSupervisor]
             │  (HTTP health endpoints)
             ▼
[Adapter::node::DeploymentHook]
             │  (Kubernetes Probe + Terraform module)
             ▼
[DevOps Stack :: K8s Controllers]
```

## Adapter & Configuration Map
- Adapter: `node::deployment::hook`
- Configuration Keys:
  - `readiness_path`: default `/health/ready`
  - `drain_timeout_s`: graceful shutdown window
- Data Contract: `HealthStatus`, `DrainSignal`

## KLogic Pattern
Connects runtime knowledge to infrastructure-as-code. KLogic tags: `node.deployment`, `k8s.probe`, `terraform.module`.

## DevOps & Observability
- Kubernetes readiness/liveness probes configured via chart values
- Terraform variable `node_drain_timeout`
- ArgoCD sync verifies deployment manifest alignment
