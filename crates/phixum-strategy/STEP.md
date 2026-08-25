# Quoting Strategy Steps (`STEP.md`)

This document outlines the sequential steps executed by the `QuoteEngine` to calculate and submit automated options quotes.

---

## 1. Automated Quoting Steps

Every recalculation cycle processed by the `QuoteEngine` executes a strict steps sequence:

```
[Spot Tick] ➔ [1. Load Snapshots] ➔ [2. Interpolate Surface] ➔ [3. Solve Greeks] ➔ [4. Inject ML Spread] ➔ [5. Submit]
```

1. **State Load**: Load the latest `OptionChainSlice` and `PortfolioGreeks` snapshots using lock-free `ArcSwap` reads.
2. **Local Volatility Interpolation**: Query the `VolSurfaceManager` using spot and maturity coordinates to fetch the interpolated local volatility.
3. **Compute Greeks**: Calculate option pricing and Greeks in parallel using a dedicated Rayon pool.
4. **Spread Optimization**: Inject optimal half-spread parameters provided by the `RegimeClassifier` and `SpreadOptimiser`.
5. **Formulate Quotes**: Generate bid/ask quoting levels around mid-IV plus half-spreads.
6. **Risk Gateway Submission**: Route generated quotes to the `RiskGateway` to validate margin and position limits.

---

## 2. Risk Control & Hedging Steps

If portfolio exposures exceed safe bounds:

1. **Delta Hedge Trigger**: The `DeltaHedger` detects a Delta limit breach.
2. **Hedge Execution**: Calculate the required underlying spot quantity to return the portfolio to a neutral state.
3. **Execution Routing**: Route underlying orders directly to the execution pipeline.
