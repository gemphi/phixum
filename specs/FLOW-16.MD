# FLOW-16 · Risk → Node Incident Hooks

**Value Pair**: `phixum-risk` ↔ `phixum-node`
**Adapter Code**: `FLOW-16`
**Intent**: Relay critical limit breaches to the runtime supervisor for circuit breaking and task shedding.

## Overview
`phixum-risk` notifies `phixum-node` when thresholds require halting quoting or shedding load. Node’s supervisor escalates by pausing strategy tasks or triggering failover scripts.

## Communication Diagram
```
[phixum-risk::CircuitBreaker]
             │  (oneshot + broadcast hybrid)
             ▼
[Adapter::risk::NodeEscalation]
             │  (RuntimeSupervisor::command)
             ▼
[phixum-node::RuntimeSupervisor]
```

## Adapter & Configuration Map
- Adapter: `risk::node::circuit_signal`
- Configuration Keys:
  - `escalation_policy`: {pause_quote, full_stop, degrade}
  - `retry_backoff_ms`: supervisor command retry delay
- Data Contract: `CircuitCommand`, `ThresholdEvidence`

## KLogic Pattern
Closes the control loop between risk governance and orchestrator. KLogic tags: `risk.circuit`, `node.supervisor`, `control.loop`.

## DevOps & Observability
- Prometheus counter `risk_circuit_trips_total`
- PagerDuty integration `Risk#CircuitBreaker` wired via node hooks
- Terraform input `node_circuit_breaker_handlers`
