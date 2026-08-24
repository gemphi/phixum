# OPR-06 · WebSocket Exchange Connection Resilience

## Motivation
Options pricing and quoting depend on real-time underlying updates and active order book feeds from the exchange. In electronic trading, network disruptions (due to ISP failures, routing hops, or exchange server resets) are inevitable. If a WebSocket connection drops, the trading engine is blinded; if it fails to detect the disconnect, it may leave stale quotes active on the exchange, risking execution against toxic flow. The exchange adapter must implement robust connection detection, fast failovers, and automated channel re-subscription.

## Industry Best Practices
1. **Heartbeat and Ping/Pong Monitoring**: Sending periodic validation requests (heartbeats) over the connection and tracking latency responses. If the exchange fails to respond within a timeout (e.g. 5 seconds), the connection is immediately aborted.
2. **Reconnection Backoff**: Reconnecting using an exponential backoff algorithm with randomized jitter to prevent the client from overwhelming the exchange API during outages.
3. **Session Rehydration**: Automatically authenticating and re-subscribing to all active data channels (spot prices, tickers, and order feeds) upon reconnection, ensuring zero lost updates.

## Decisions & Justification in PHIXUM
* **Deribit Connection Controller**: The adapter inside [phixum-deribit](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-deribit) manages connection state using an asynchronous Tokio loop.
* **Resilient Reconnection Loop**: Reconnection is configured with exponential backoff:
  - Initial wait: 1 second
  - Max wait: 30 seconds
  - Max retries: 10
  If the max retry limit is breached, the supervisor escalates by triggering a circuit breaker and pausing the quoting engine to avoid trading with incomplete data.
* **Automatic Re-Subscription**: The adapter stores an active list of subscribed instrument channels. Upon successful reconnection, it runs `DeribitAdapter::authenticate()` and sends batch subscription requests before re-enabling quote updates.
* **Observability Instrumentation**: Each connection reset increments the Prometheus counter `phixum_ws_reconnects_total`, which is hooked into alerting rules.

## Operational Gains
* **Network Blip Failover**: Automated connection recovery occurs in under 2 seconds during minor network disruptions, without operator intervention.
* **Stale Quote Mitigation**: Immediately dropping active quotes during connection dropouts prevents the system from being filled on stale price levels.
