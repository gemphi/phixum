# Transaction Event Flow (`FLOW.MD`)

Details the high-speed **Data Flow** across asynchronous processing threads in the single-tree engine.

```
       [Deribit Exchange Server]
                 │
                 │ WebSockets (JSON-RPC)
                 ▼
     [WS Data Task - Thread Core 0]
                 │
                 │ SPSC bounded channel (Capacity 4096)
                 ▼
     [Quote Engine - Thread Core 1] <═══ Lock-free load ═══ [Shared State]
                 │
                 │ (1) OrderRequest
                 ▼
       [RiskGateway Gatekeeper]
                 │
                 │ (2) Linear Move (CollateralResource)
                 ▼
       [OrderManager Executor]
                 │
                 │ (3) WS Execution Submit
                 ▼
       [Local Matching/Deribit]
                 │
                 │ (4) FillEvent
                 ▼
       [Postgres Persistence] (Three-Phase Commit staging)
```

## Modular Flow Index (`FLOW-01` → `FLOW-32`)

| Flow | Crate Link | Summary |
|------|------------|---------|
| [FLOW-01](./FLOW-01.MD) | model → pricing | Canonical instrument snapshot relay |
| [FLOW-02](./FLOW-02.MD) | model → risk | Risk limit seeding with shared vocabulary |
| [FLOW-03](./FLOW-03.MD) | model → strategy | Strategy lexicon hydration |
| [FLOW-04](./FLOW-04.MD) | model → execution | Order schema consistency |
| [FLOW-05](./FLOW-05.MD) | pricing → strategy | Vol surface delivery to quote engine |
| [FLOW-06](./FLOW-06.MD) | pricing → ml | Feature stream for shadow training |
| [FLOW-07](./FLOW-07.MD) | pricing → research | Replay snapshots for experiments |
| [FLOW-08](./FLOW-08.MD) | pricing → grpc | Analytics stream for external clients |
| [FLOW-09](./FLOW-09.MD) | strategy → risk | Pre-trade gate validation |
| [FLOW-10](./FLOW-10.MD) | strategy → execution | Deterministic order sequencing |
| [FLOW-11](./FLOW-11.MD) | strategy → node | Runtime task registration |
| [FLOW-12](./FLOW-12.MD) | strategy → network | Quote broadcast fanout |
| [FLOW-13](./FLOW-13.MD) | risk → execution | Collateral grants |
| [FLOW-14](./FLOW-14.MD) | risk → persistence | Audit ledger writes |
| [FLOW-15](./FLOW-15.MD) | risk → grpc | Operator dashboards |
| [FLOW-16](./FLOW-16.MD) | risk → node | Circuit breaker hooks |
| [FLOW-17](./FLOW-17.MD) | execution → deribit | Venue RPC bridge |
| [FLOW-18](./FLOW-18.MD) | execution → persistence | Trade journal commits |
| [FLOW-19](./FLOW-19.MD) | execution → grpc | Order feed stream |
| [FLOW-20](./FLOW-20.MD) | execution → node | Health telemetry |
| [FLOW-21](./FLOW-21.MD) | deribit → network | Market tick fanout |
| [FLOW-22](./FLOW-22.MD) | deribit → persistence | Raw log durability |
| [FLOW-23](./FLOW-23.MD) | deribit → ml | Market feature ingress |
| [FLOW-24](./FLOW-24.MD) | deribit → research | Latency probes |
| [FLOW-25](./FLOW-25.MD) | node → grpc | Control plane |
| [FLOW-26](./FLOW-26.MD) | node → ml | Drift alerts |
| [FLOW-27](./FLOW-27.MD) | node → observability | Metrics/log bridge |
| [FLOW-28](./FLOW-28.MD) | node → devops deploy | Health hooks |
| [FLOW-29](./FLOW-29.MD) | network → grpc | Streaming hub |
| [FLOW-30](./FLOW-30.MD) | network → persistence | Replay buffer |
| [FLOW-31](./FLOW-31.MD) | research → strategy | Alpha promotions |
| [FLOW-32](./FLOW-32.MD) | ml → strategy | Tactical overrides |
