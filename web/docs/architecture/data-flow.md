---
id: data-flow
title: System Data Flow
---

The PHIXUM platform processes real-time events using a single-tree flow designed for ultra-low latency:

```
[Exchange WebSockets] ➔ [EventBus] ➔ [QuoteEngine] ➔ [RiskGateway] ➔ [OrderManager]
```

1. **Tick Event**: High-speed price feeds are pushed over SPSC channels.
2. **Greeks Computation**: Rayon parallel work-stealing processes math computations.
3. **Pre-Trade Validation**: The non-bypassable `RiskGateway` evaluates exposure limits.
4. **Execution routing**: Orders are submitted to exchange clients or matched locally.
