# FLOW-11 · Strategy → Node Task Supervisor

**Value Pair**: `phixum-strategy` ↔ `phixum-node`
**Adapter Code**: `FLOW-11`
**Intent**: Register Tokio tasks spawned by the strategy layer under the global runtime supervisor tree.

## Overview
`phixum-strategy` tasks (quote loop, hedger, regime filter) are launched through `phixum-node`’s supervisor registry. This keeps cancellation, restarts, and telemetry unified.

## Communication Diagram
```
[phixum-strategy::StrategySupervisor]
             │  (InfallibleMutex<SupervisorHandle>)
             ▼
[Adapter::strategy::NodeRegistrar]
             │  (Tokio::spawn_with handle)
             ▼
[phixum-node::RuntimeSupervisor]
```

## Adapter & Configuration Map
- Adapter: `strategy::node::task_registry`
- Configuration Keys:
  - `task_family`: {quote, hedger, breaker}
  - `restart_policy`: exponential backoff parameters
- Data Contract: `TaskDescriptor`, `SupervisorHandle`

## KLogic Pattern
Part of the async runtime tree binding where strategy leaves attach to the root orchestrator. KLogic tags: `strategy.runtime`, `node.supervisor`, `tasks.linear`.

## DevOps & Observability
- Prometheus counter `strategy_task_restarts_total`
- Loki log stream `strategy-supervisor` aggregated by task family
- Terraform variable `node_supervisor_pool_size`
