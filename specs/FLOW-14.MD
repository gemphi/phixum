# FLOW-14 · Risk → Persistence Safeguard

**Value Pair**: `phixum-risk` ↔ `phixum-persistence`
**Adapter Code**: `FLOW-14`
**Intent**: Write limit-breach evidence and collateral snapshots into the durability layer for audit.

## Overview
`phixum-persistence` receives structured events whenever risk identifies limit threshold crossings. Events are recorded via the three-phase commit log to keep forensic trails consistent.

## Communication Diagram
```
[phixum-risk::LimitMonitor]
             │  (SPSC channel, capacity 128)
             ▼
[Adapter::risk::PersistenceAudit]
             │  (3PC writer)
             ▼
[phixum-persistence::AuditLedger]
```

## Adapter & Configuration Map
- Adapter: `risk::persistence::limit_audit`
- Configuration Keys:
  - `retention_blocks`: number of hot blocks kept in memory
  - `audit_topic`: Kafka topic for downstream compliance (optional)
- Data Contract: `LimitBreachEvent`, `CollateralSnapshot`

## KLogic Pattern
Feeds governance knowledge nodes under `RBRAN-01`. KLogic tags: `risk.audit`, `persistence.3pc`, `compliance.trail`.

## DevOps & Observability
- Prometheus counter `risk_limit_breach_total`
- Grafana panel “Risk Breach Heatmap” drawing from audited data
- Terraform variable `persistence_audit_replication`
