# OPR-08 · Quoting Latency Telemetry

## Motivation
In market making, quoting latency is the duration between receiving a market tick and submitting an updated quote. Jitter or latency spikes (caused by OS context-switching, page faults, or lock contention) can result in quotes arriving late at the exchange, leading to execution against outdated prices. Tracking latency using high-resolution telemetry is essential to maintain target SLAs and detect performance degradation.

## Industry Best Practices
1. **Low-Overhead Telemetry**: Utilizing high-resolution CPU registers (e.g. `std::time::Instant` on modern operating systems) to measure intervals with minimal measurement overhead.
2. **Histogram Distribution**: Using logarithmic histogram buckets to capture the distribution profile (specifically P50, P95, and P99 percentiles) instead of relying on simple averages.
3. **Anomalous Latency Alerts**: Logging warnings and capturing trace context immediately when a transaction execution time exceeds predefined thresholds.

## Decisions & Justification in PHIXUM
* **High-Resolution Telemetry**: The Quote Engine is instrumented using `std::time::Instant` to measure execution durations in nanoseconds.
* **Logarithmic Histograms**: PHIXUM exposes the `phixum_quote_update_latency_ns` metric with specialized bucket boundaries ($1000$ ns to $10,000,000$ ns) to capture latency profiles in both sandbox and live modes.
* **Latency Alerting Hook**: If a quote engine cycle duration exceeds `latency_alert_threshold_us` (default 5000 µs), a structured warning is emitted:
  ```rust
  if duration_us > config.latency_alert_threshold_us {
      tracing::warn!(latency_us = duration_us, "latency alert threshold breached");
  }
  ```
  This warning provides context to investigate compiler regressions or OS thread scheduling issues.

## Operational Gains
* **Latency Distribution Profiling**: Percentile metrics (P50, P95, P99) are exposed via Grafana to track SLA compliance.
* **Early Warning System**: Operations teams are alerted immediately if disk access or locking issues affect hot-path quoting loops.
