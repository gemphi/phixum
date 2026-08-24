# Subcomponent Subscriptions (`SUB.MD`)

In PHIXUM, all background tasks and exchange feeds are modeled as independent **Subscription Nodes** of the logical system tree.

## 1. WebSocket Channel Subscriptions
The exchange client manages real-time socket connections by subscribing to distinct channels on Deribit:
* `deribit_price_index.btc_usd`: Used for spotting real-time underlying price moves.
* `ticker.BTC-25DEC24-50000-C.raw`: High-frequency delta/gamma bid-ask shifts.
* `user.orders.any.any.raw`: Tracks private client fills and state cancellations.

## 2. Event Routing Nodes
Once a channel payload is received:
```
WebSocket Raw JSON ➔ SPSC Dispatcher ➔ EventBus Distribution Node
```
* High-priority feeds are routed directly to SPSC bounds.
* Low-priority updates are scattered to the telemetry scrapers.
