---
sidebar_position: 2
id: greeks
title: Greeks and Risk Metrics
---

# Greeks and Risk Metrics

Greeks measure the sensitivity of option prices to various factors. phixum computes and aggregates Greeks for portfolio risk management.

## First-Order Greeks

### Delta (Δ)

Measures price sensitivity to underlying movement.

| Type | Range | Interpretation |
|------|-------|----------------|
| Call | 0 to 1 | Shares equivalent |
| Put | -1 to 0 | Short shares equivalent |
| ATM | ~0.5 | Balanced exposure |

**Portfolio Use**:
```rust
// Net delta exposure
let net_delta = positions.iter()
    .map(|p| p.greeks.delta * p.quantity * multiplier)
    .sum::<f64>();

// Hedge requirement
let hedge_size = -net_delta / underlying_price;
```

### Vega (V)

Measures sensitivity to volatility changes.

- **Long options**: Positive vega (benefit from vol increase)
- **Short options**: Negative vega (hurt by vol increase)
- **ATM options**: Highest vega exposure

### Theta (Θ)

Measures time decay (usually negative).

- **Short-term options**: Higher theta (faster decay)
- **ATM options**: Highest theta
- **Weeklies**: Extreme theta near expiration

### Rho (ρ)

Measures sensitivity to interest rates.

- Usually small for short-dated options
- More significant for LEAPS (long-term)

## Second-Order Greeks

### Gamma (Γ)

Rate of change of delta (acceleration).

- **High gamma**: Delta changes rapidly (dangerous near expiration)
- **Short gamma**: Negative gamma exposure (unlimited risk)
- **ATM, near expiry**: Maximum gamma

**Gamma Risk**:
```rust
// Gamma P&L approximation
let gamma_pnl = 0.5 * gamma * (price_change * price_change);
```

### Vanna

Cross-greek: sensitivity of delta to volatility.

```
Vanna = ∂Δ/∂σ = ∂V/∂S
```

Important for volatility skew trading.

### Volga

Volatility gamma: sensitivity of vega to volatility.

```
Volga = ∂V/∂σ
```

Important for volatility of volatility trading.

## Portfolio Greeks Aggregation

phixum uses parallel reduction for portfolio Greeks:

```rust
use rayon::prelude::*;

pub fn compute_portfolio_greeks_parallel(
    positions: &[Position],
) -> PortfolioGreeks {
    positions
        .par_iter()
        .map(|p| p.greeks * p.quantity)
        .reduce(|| PortfolioGreeks::zero(), |a, b| a + b)
}
```

**Confluence Property**: Addition is order-independent, enabling parallel computation without locks.

## Risk Limits

### Per-Instrument Limits

```rust
pub struct RiskLimits {
    max_delta_per_instrument: f64,
    max_vega_per_instrument: f64,
    max_gamma_per_instrument: f64,
    max_notional_per_instrument: f64,
}
```

### Portfolio Limits

```rust
pub struct PortfolioRiskLimits {
    max_net_delta: f64,
    max_net_vega: f64,
    max_net_gamma: f64,
    max_total_notional: f64,
}
```

## Greeks-Based Hedging

### Delta Hedging

```rust
// Calculate hedge size
let hedge_delta = -portfolio_greeks.delta;
let futures_contracts = hedge_delta / futures_delta / contract_size;

// Execute hedge
order_manager.place_order(OrderRequest {
    instrument_id: "BTC-PERPETUAL".to_string(),
    side: if futures_contracts > 0.0 { Side::Buy } else { Side::Sell },
    quantity: futures_contracts.abs(),
    order_type: OrderType::Market,
});
```

### Vega Hedging

Use variance swaps or options on correlated underlyings to hedge volatility exposure.

## Scenario Analysis

### Shock Scenarios

```rust
pub struct Scenario {
    pub price_shock: f64,      // ±10%
    pub vol_shock: f64,        // ±20%
    pub time_shock: Duration,  // -1 day
}

pub fn scenario_pnl(portfolio: &Portfolio, scenario: &Scenario) -> f64 {
    let delta_pnl = portfolio.greeks.delta * scenario.price_shock;
    let gamma_pnl = 0.5 * portfolio.greeks.gamma 
        * scenario.price_shock * scenario.price_shock;
    let vega_pnl = portfolio.greeks.vega * scenario.vol_shock;
    let theta_pnl = portfolio.greeks.theta * scenario.time_shock.as_days_f64();
    
    delta_pnl + gamma_pnl + vega_pnl + theta_pnl
}
```

### Worst Case Analysis

Compute P&L across grid of price/vol scenarios:

```rust
for price in -0.20..=0.20, step 0.05 {
    for vol in -0.30..=0.30, step 0.10 {
        let scenario = Scenario { price, vol, time: -1.day() };
        let pnl = scenario_pnl(&portfolio, &scenario);
        // Track worst case
    }
}
```

## Real-Time Monitoring

phixum exposes Greeks via Prometheus metrics:

```
# HELP phixum_portfolio_delta Net portfolio delta
# TYPE phixum_portfolio_delta gauge
phixum_portfolio_delta{underlying="BTC"} 150.5

# HELP phixum_portfolio_vega Net portfolio vega
# TYPE phixum_portfolio_vega gauge  
phixum_portfolio_vega{underlying="BTC"} 2500.0

# HELP phixum_risk_utilization Risk limit utilization (0-1)
# TYPE phixum_risk_utilization gauge
phixum_risk_utilization{limit="delta"} 0.75
```

## References

- Taleb, N.N. (1997). "Dynamic Hedging"
- Wilmott, P. (2006). "Paul Wilmott on Quantitative Finance"
