# OPR-12 · Prometheus Metrics & Custom Histograms

## Motivation
Operating a low-latency trading engine in production requires real-time observability. Without detailed system metrics, developers and operators cannot diagnose performance regressions, latency spikes, or execution failures. Setting up standardized telemetry collection and dashboard metrics is a core DevOps practice, ensuring the system's performance limits are continuously monitored and validated.

## Industry Best Practices
1. **Pull-Based Telemetry Collection**: Exposing a lightweight HTTP `/metrics` endpoint that can be scraped regularly by monitoring servers (such as Prometheus).
2. **Standardized Metrics Classes**:
   - **Counters**: Used for monotonic rising values (e.g., total fills, total orders, connection retries).
   - **Gauges**: Used for current values that fluctuate (e.g., net position exposure, active open order counts).
   - **Histograms**: Used to track latency distributions across defined boundaries.
3. **Logarithmic Histogram Buckets**: Selecting bucket boundaries that capture execution latencies from microseconds to milliseconds, ensuring accurate P99 latency tracking.

## Decisions & Justification in PHIXUM
* **Hyper Metrics Listener**: The main binary registers a Prometheus endpoint exposing system metrics. By default, it runs an HTTP listener on port `9090`.
* **Low-Latency Metrics Logging**: Metrics calculations use atomic variables to ensure recording updates does not introduce lock delays on hot paths.
* **Latency Histogram Buckets**: Latency metrics are recorded in nanoseconds using custom buckets tailored for options execution:
  - `phixum_quote_update_latency_ns`: Measures duration from market data tick receipt to quote submission.
  - `phixum_greeks_computation_latency_ns`: Tracks portfolio Greeks parallel recalculation speed.
  - `phixum_order_roundtrip_latency_ns`: Monitors the duration from order submission to exchange acknowledgement.
* **System Health Counters**: PHIXUM tracks operational events using counters:
  - `phixum_fills_total`: Incremented on every trade fill.
  - `phixum_orders_submitted_total`: Monitored to track quoting frequency.
  - `phixum_orders_rejected_by_risk_total`: Tracks risk gateway limit breaches.
  - `phixum_ws_reconnects_total`: Tracks WebSocket connection reliability.

## Operational Gains
* **Real-Time Dashboards**: Metrics are visualized via Grafana, providing operators with a view of system latency, fills/sec, and connection health.
* **Automated Alerting**: Prometheus alerts trigger PagerDuty notifications if P99 quoting latency exceeds 1ms, or if risk rejections spike.
