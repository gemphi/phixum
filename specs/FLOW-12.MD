# FLOW-12 · Strategy → Network Broadcast Adapters

**Value Pair**: `phixum-strategy` ↔ `phixum-network`
**Adapter Code**: `FLOW-12`
**Intent**: Emit quote updates and hedging intents onto internal broadcast channels for downstream consumers.

## Overview
`phixum-network` hosts high-performance broadcast channels. Strategy publishes quote delta events, which the network layer serializes to WebSocket and gRPC endpoints.

## Communication Diagram
```
[phixum-strategy::QuoteEngine]
             │  (tokio::sync::broadcast, capacity 2048)
             ▼
[Adapter::strategy::NetworkQuoteBus]
             │  (Serde JSON + Binary mux)
             ▼
[phixum-network::BroadcastHub]
```

## Adapter & Configuration Map
- Adapter: `strategy::network::quote_bus`
- Configuration Keys:
  - `wire_format`: {json, bincode}
  - `fanout_profile`: {desk, external, replay}
- Data Contract: `QuoteUpdate`, `HedgeIntent`

## KLogic Pattern
Provides the lateral link between strategy logic and outer transport surfaces. KLogic tags: `strategy.network`, `broadcast.lockfree`, `fanout.profile`.

## DevOps & Observability
- Prometheus metric `network_quote_bus_backpressure`
- Alert when dropped messages exceed 0.1%
- Terraform var `network_broadcast_protocols`
