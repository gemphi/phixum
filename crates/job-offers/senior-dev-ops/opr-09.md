# OPR-09 · Volatility Surface Model Fallback Operations

## Motivation
Options pricing models rely on the implied volatility (IV) surface to compute Greeks and fair-value quotes. The IV surface is constructed by interpolating market quotes across various strikes and expiries. However, during periods of extreme volatility or when an exchange is experiencing issues, the number of active option listings or updates may drop. If the interpolation algorithm (such as a cubic spline) does not receive sufficient data points, it can fail to converge or yield mathematically invalid results, which can halt the engine or produce invalid quotes. Designing resilient fallback mechanisms ensures continuous quoting operations.

## Industry Best Practices
1. **Fallback Interpolation Methods**: Using robust, simpler interpolation methods (such as linear interpolation or flat-vol models) when advanced algorithms (like cubic splines) lack sufficient input points.
2. **Output Sanitization and Clamping**: Validating all interpolated outputs to ensure they fall within realistic ranges (e.g. preventing negative volatility calculations).
3. **Graceful Failover Flags**: Exposing metrics and raising alerts immediately when the system drops into fallback modes, allowing operators to monitor surface health.

## Decisions & Justification in PHIXUM
* **Dual-Interpolation Spline Strategy**: The Option Chain Manager implements a hybrid interpolation approach:
  - If three or more strikes are active for an expiry, it uses a cubic spline.
  - If fewer than three strikes are available, it falls back to linear interpolation to prevent numerical solver errors.
* **Safe Convergence Clamping**: Implied volatility calculations are clamped to $[1e-6, 10.0]$. If a calculation fails to converge, the solver returns `0.0` rather than propagating a `NaN` value, preventing arithmetic panics in subsequent options calculations.
* **Fallback Status Metrics**: Fallback events are logged as metrics, allowing operations teams to track when the engine is quoting using a degraded volatility surface model.

## Operational Gains
* **Stable Quoting Under Load**: The trading engine continues to quote option contracts during periods of sparse exchange updates, preventing system downtime.
* **Protection Against Mathematical Failures**: Numerical bounds clamping prevents calculation errors from propagating to the pre-trade risk checks or order submission loops.
