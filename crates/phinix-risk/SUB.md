# Risk Exposure & Collateral Subscriptions (`SUB.md`)

This document maps how the `phixum-risk` module subscribes to systemic events to track and regulate aggregate options exposure.

---

## 1. System Exposure Subscriptions

To execute pre-trade validation, the `RiskGateway` subscribes to key continuous updates:

* **`SharedGreeks` Snapshot**: Loads atomic references to the overall portfolio Greeks using lock-free `ArcSwap` reads to monitor net Delta, Gamma, Vega, and Theta.
* **`CollateralPool` Feed**: Tracks real-time margin changes, collateral asset locks, and liquidations.
* **Exchange Account Summaries**: Ingests updated margin balances and positions straight from active exchange adapters.

---

## 2. Invariants Distribution

If a risk threshold is breached:
```
[Limit Breach] ➔ [Emit RiskRejection] ➔ [Reject Client Order] ➔ [Log Telemetry Alert]
```

* **`RiskRejection` Events**: Broadcasts structured error envelopes explaining the specific limit violated (e.g. `DeltaLimitBreached`).
* **Prometheus Telemetry**: Publishes risk status and exposure states to Prometheus gauges (`phixum_portfolio_delta`) for dashboard monitoring.
