# Quoting Engine Event Subscriptions (`SUB.md`)

This document maps how the `phixum-strategy` module integrates with real-time snapshots and pricing signals to drive automated options quoting.

---

## 1. System State Subscriptions

To execute the market-making loops, the `QuoteEngine` subscribes to key local snapshots:

* **`SharedChain` Snapshot**: Loads atomic references to the global option chains using lock-free `ArcSwap` reads to monitor strikes, active bids, and asks.
* **`SharedGreeks` Snapshot**: Loads atomic references to the overall portfolio Greeks to ensure quoting stays within Delta and Vega bounds.
* **`MarketDataTick` (Spot Index)**: Ingests raw spot updates immediately to trigger contract-level recalculations.

---

## 2. Inbound/Outbound Propagation

When a recalculation tick completes:
```
[Spot Tick] ➔ [Greeks recalculation] ➔ [Generate Quotes] ➔ [Submit QuoteUpdate] ➔ [gRPC Streaming]
```

* **`QuoteUpdate` Broadcast**: Dispatches newly generated quotes directly to external clients and streaming servers.
* **`OrderRequest` Submission**: Routes newly generated limit orders straight to the `RiskGateway` for pre-trade validations.
