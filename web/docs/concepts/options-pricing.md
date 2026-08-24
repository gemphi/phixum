---
sidebar_position: 1
id: options-pricing
title: Options Pricing
---

# Options Pricing

phixum implements the Black-Scholes-Merton model for European option pricing with extensions for crypto derivatives.

## Black-Scholes Formula

For a European call option:

```
C = S * e^((b-r)T) * N(d1) - K * e^(-rT) * N(d2)

Where:
d1 = [ln(S/K) + (b + σ²/2)T] / (σ√T)
d2 = d1 - σ√T
```

For a put option:

```
P = K * e^(-rT) * N(-d2) - S * e^((b-r)T) * N(-d1)
```

Variables:
- **S**: Spot price
- **K**: Strike price
- **T**: Time to expiration (years)
- **r**: Risk-free rate
- **b**: Cost of carry (r - dividend yield)
- **σ**: Implied volatility
- **N()**: Cumulative normal distribution

## Greeks Computation

### Delta (Δ)

Rate of change of option price with respect to underlying price.

```
Call: Δ = e^((b-r)T) * N(d1)
Put:  Δ = e^((b-r)T) * (N(d1) - 1)
```

### Gamma (Γ)

Rate of change of delta with respect to underlying price.

```
Γ = e^((b-r)T) * n(d1) / (S * σ * √T)
```

### Vega (V)

Sensitivity to volatility changes.

```
V = S * e^((b-r)T) * n(d1) * √T
```

### Theta (Θ)

Time decay - rate of change with respect to time.

```
Call: Θ = -S * e^((b-r)T) * n(d1) * σ / (2√T) - (b-r) * S * e^((b-r)T) * N(d1) - r * K * e^(-rT) * N(d2)
```

### Rho (ρ)

Sensitivity to interest rate changes.

```
Call: ρ = K * T * e^(-rT) * N(d2)
Put:  ρ = -K * T * e^(-rT) * N(-d2)
```

## f32 Fast Path

phixum uses f32 for Greeks computation on the hot path:

```rust
// ~4x faster than f64, <1e-4 relative error
let greeks = compute_greeks::<f32>(s, k, t, r, b, vol, is_call);
```

**Benefits**:
- SIMD width: 8 lanes vs 4 for f64 (AVX2)
- Cache efficiency: 2x more values per cache line
- Polynomial approximations faster than f64 `erf`

**Trade-off**: f64 used for risk aggregation where precision is critical.

## Implied Volatility

phixum uses Halley's method with full convergence fallback:

```rust
pub fn imply_vol(
    mkt_price: f64,
    s: f64,
    k: f64,
    t: f64,
    r: f64,
    b: f64,
    is_call: bool,
) -> f64 {
    // Halley iteration (quadratic convergence)
    // Falls back to Brent's method if Halley fails
}
```

### Convergence Criteria

1. Try Halley's method (3-4 iterations typical)
2. If Halley diverges, use Brent's method (guaranteed convergence)
3. Maximum 50 iterations
4. Tolerance: 1e-10

## Cost of Carry for Crypto

For crypto options (no dividends, funding rate effects):

```
b = r - funding_rate
```

Deribit perpetual funding rates are used to adjust cost of carry.

## Volatility Surface

phixum constructs a volatility surface from sparse market data:

```rust
pub struct VolSurfaceManager {
    points: Vec<VolPoint>, // (strike, expiry, iv)
}

impl VolSurfaceManager {
    pub fn interpolate(&self, strike: f64, expiry: f64) -> f64 {
        // Bilinear interpolation
        // Falls back to nearest if out of bounds
    }
}
```

## Performance Benchmarks

| Operation | f32 | f64 | Speedup |
|-----------|-----|-----|---------|
| Single Greek | 12 ns | 45 ns | 3.8x |
| 500 Portfolio | 6.2 ms | 24 ms | 3.9x |
| IV Solve | 150 ns | 580 ns | 3.9x |

## References

- Black, F. & Scholes, M. (1973). "The Pricing of Options and Corporate Liabilities"
- Merton, R.C. (1973). "Theory of Rational Option Pricing"
- Gatheral, J. (2006). "The Volatility Surface"
