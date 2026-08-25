# Deribit Feed & Channel Subscriptions (`SUB.md`)

This document maps how the `phixum-deribit` module manages channel-level subscriptions with the Deribit options exchange.

---

## 1. Active Channel Subscriptions

Upon establishing connection, the `DeribitWebSocketClient` subscribes to explicit JSON-RPC channels:

* **`deribit_price_index.btc_usd`**: Used as the global underlying spot reference.
* **`ticker.BTC-any-any.raw`**: Streams high-frequency, raw quotes and BBO levels for all option contracts.
* **`user.orders.any.any.raw`**: Streams private execution state updates (fills, cancels) to manage the order lifecycle.
* **`user.trades.any.any.raw`**: Captured for trade logging and exact cost-basis accounting.

---

## 2. Low-Overhead Parsing & Distribution

```
[WebSocket Frame] ➔ [JSON-RPC Decode] ➔ [PrioritisedItem Map] ➔ [SPSC EventBus]
```

* **Zero-Allocation Deserialization**: Incoming frames are parsed using `serde_json` directly into pre-allocated memory buffers, bypassing heap-allocation delays on the hot-path.
* **Prioritized Ingest**: Decoded messages are mapped to `PrioritisedItem` structures and pushed onto the `EventBus` to secure fast CPU processing for trade updates over normal ticks.
