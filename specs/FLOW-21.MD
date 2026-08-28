# FLOW-21 · Deribit → Network Tick Fanout

**Value Pair**: `phixum-deribit` ↔ `phixum-network`
**Adapter Code**: `FLOW-21`
**Intent**: Broadcast inbound Deribit market data across internal channels with minimal latency.

## Overview
`phixum-deribit` receives JSON-RPC notifications over WebSocket. It forwards normalized `TickEvent` structures through `phixum-network`, which fans out to strategy, research, and persistence subscribers.

## Communication Diagram
```
[phixum-deribit::WebSocketClient]
             │  (WS frame → TickEvent)
             ▼
[Adapter::deribit::NetworkTickFanout]
             │  (crossbeam broadcast hub)
             ▼
[phixum-network::TickDistributor]
```

## Adapter & Configuration Map
- Adapter: `deribit::network::tick_fanout`
- Configuration Keys:
  - `fanout_domains`: {strategy, research, replay}
  - `tick_sample_rate`: optional down-sample factor
- Data Contract: `TickEvent`, `BookDepth`, `FundingRate`

## KLogic Pattern
Forms the ingress leaf for the entire tree, feeding the left branch. KLogic tags: `deribit.ingress`, `network.fanout`, `tick.lowlatency`.

## DevOps & Observability
- Prometheus counter `deribit_ticks_total`
- Alert when `tick_sample_rate` deviates from config
- Terraform `network_tick_fanout_replicas`
