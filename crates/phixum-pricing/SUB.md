# Pricing Event Subscriptions (`SUB.md`)

This document maps how the `phixum-pricing` module integrates with the centralized event routing system to receive inputs and publish computed risk metrics.

---

## 1. Input Event Subscriptions

The pricing engine subscribes to key market data feeds distributed via the `EventBus`:

* **`MarketDataTick` (Spot Index)**: Emitted from the exchange client when underlying indices shift. Ingested immediately to trigger contract-level recalculations.
* **`DvolUpdate` (Deribit Volatility Index)**: Used as a global anchor for volatility regime classification and fallback smile calibration.
* **`OptionChainSlice` (Expiry Maps)**: Provides point-in-time snapshots of all resting strikes, active bids, and active offers per maturity.

---

## 2. Output Event Dispatch

Once Greeks and option prices are solved, results are serialized and dispatched to active strategy nodes:

```
[Computed Greeks] ➔ [GreeksUpdate Event] ➔ [EventBus Distribution Node] ➔ [QuoteEngine Loop]
```

* **`GreeksUpdate`**: Distributes updated Greeks data (`delta`, `gamma`, `vega`, `theta`, `rho`) for each option strike.
* **`QuoteUpdate` (Simulated feeds)**: Broadcasts theoretical options pricing limits to local paper-trading or shadow-mode modules.
* **Telemetry Scrapers**: Forwards computed metrics to Prometheus gauges (`phixum_portfolio_delta`) for real-time risk monitoring.
