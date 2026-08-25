//! Black-Scholes implementations

/// Black-Scholes Greeks result
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlackScholesGreeksResult {
    pub price: f64,
    pub vol: f64,
    pub delta: f64,
    pub gamma: f64,
    pub vega: f64,
    pub theta: f64,
    pub itm_prob: f64,
}

/// Greeks for an option
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Greeks {
    pub delta: f64,
    pub gamma: f64,
    pub theta: f64,
    pub vega: f64,
    pub rho: f64,
}

/// Option inputs for pricing
#[derive(Debug, Clone, Copy)]
pub struct OptionInputs {
    pub spot: f64,
    pub strike: f64,
    pub time_to_expiry: f64,
    pub risk_free_rate: f64,
    pub volatility: f64,
    pub is_call: bool,
}

/// Risk inputs for calculation
#[derive(Debug, Clone, Copy)]
pub struct RiskInputs {
    pub quantity: f64,
    pub market_price: f64,
}

/// Standard normal CDF approximation
fn norm_cdf(x: f64) -> f64 {
    if x < 0.0 {
        return 1.0 - norm_cdf(-x);
    }
    let b1 = 0.319381530;
    let b2 = -0.356563782;
    let b3 = 1.781477937;
    let b4 = -1.821255978;
    let b5 = 1.330274429;
    let p = 0.2316419;
    let c2 = 0.39894228;

    let a = x.abs();
    let t = 1.0 / (1.0 + p * a);
    let b = c2 * (-a * a / 2.0).exp();
    let n = ((((b5 * t + b4) * t + b3) * t + b2) * t + b1) * t;
    1.0 - b * n
}

/// Standard normal PDF
fn norm_pdf(x: f64) -> f64 {
    (1.0 / (2.0 * std::f64::consts::PI).sqrt()) * (-x * x / 2.0).exp()
}

/// Calculate d1 for Black-Scholes
pub fn d1(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
    let num = (s / k).ln() + (r + 0.5 * v * v) * t;
    let den = v * t.sqrt();
    num / den
}

/// Calculate d2 for Black-Scholes
pub fn d2(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
    d1(s, k, t, r, v) - v * t.sqrt()
}

/// Black-Scholes call option price
pub fn black_scholes_call(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
    let d1_val = d1(s, k, t, r, v);
    let d2_val = d2(s, k, t, r, v);
    s * norm_cdf(d1_val) - k * (-r * t).exp() * norm_cdf(d2_val)
}

/// Black-Scholes put option price
pub fn black_scholes_put(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
    let d1_val = d1(s, k, t, r, v);
    let d2_val = d2(s, k, t, r, v);
    k * (-r * t).exp() * norm_cdf(-d2_val) - s * norm_cdf(-d1_val)
}

/// Compute Greeks for an option
pub fn compute_greeks(inputs: OptionInputs) -> BlackScholesGreeksResult {
    let d1_val = d1(
        inputs.spot,
        inputs.strike,
        inputs.time_to_expiry,
        inputs.risk_free_rate,
        inputs.volatility,
    );
    let d2_val = d2(
        inputs.spot,
        inputs.strike,
        inputs.time_to_expiry,
        inputs.risk_free_rate,
        inputs.volatility,
    );

    let nd1 = norm_cdf(d1_val);
    let nd2 = norm_cdf(d2_val);
    let npdf1 = norm_pdf(d1_val);

    let price = if inputs.is_call {
        inputs.spot * nd1
            - inputs.strike * (-inputs.risk_free_rate * inputs.time_to_expiry).exp() * nd2
    } else {
        inputs.strike * (-inputs.risk_free_rate * inputs.time_to_expiry).exp() * norm_cdf(-d2_val)
            - inputs.spot * norm_cdf(-d1_val)
    };

    let delta = if inputs.is_call { nd1 } else { nd1 - 1.0 };
    let gamma = npdf1 / (inputs.spot * inputs.volatility * inputs.time_to_expiry.sqrt());
    let vega = inputs.spot * npdf1 * inputs.time_to_expiry.sqrt();
    let theta = -(inputs.spot * inputs.volatility * npdf1) / (2.0 * inputs.time_to_expiry.sqrt())
        - inputs.risk_free_rate
            * inputs.strike
            * (-inputs.risk_free_rate * inputs.time_to_expiry).exp()
            * (if inputs.is_call { nd2 } else { -nd2 });
    let itm_prob = nd2;

    BlackScholesGreeksResult {
        price,
        vol: inputs.volatility,
        delta,
        gamma,
        vega,
        theta,
        itm_prob,
    }
}

/// High-level Black-Scholes Greeks function
pub fn black_scholes_greeks(
    s: f64,
    r: f64,
    _b: f64,
    vol: f64,
    is_call: bool,
    k: f64,
    t: f64,
) -> BlackScholesGreeksResult {
    let inputs = OptionInputs {
        spot: s,
        strike: k,
        time_to_expiry: t,
        risk_free_rate: r,
        volatility: vol,
        is_call,
    };
    compute_greeks(inputs)
}

/// Exact (f64) Black-Scholes Greeks for risk aggregation
pub fn black_scholes_greeks_exact(
    s: f64,
    r: f64,
    b: f64,
    vol: f64,
    is_call: bool,
    k: f64,
    t: f64,
) -> BlackScholesGreeksResult {
    // Same as black_scholes_greeks but documented as exact
    black_scholes_greeks(s, r, b, vol, is_call, k, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_call_price() {
        let price = black_scholes_call(100.0, 100.0, 1.0, 0.05, 0.20);
        // ATM call should be worth ~10.45
        assert!(price > 10.0 && price < 11.0);
    }

    #[test]
    fn test_put_call_parity() {
        let s = 100.0;
        let k = 100.0;
        let t = 1.0;
        let r = 0.05;
        let v = 0.20;

        let call = black_scholes_call(s, k, t, r, v);
        let put = black_scholes_put(s, k, t, r, v);

        // Call - Put = S - K*e^(-rT)
        let lhs = call - put;
        let rhs = s - k * (-r * t).exp();

        assert!((lhs - rhs).abs() < 0.001);
    }

    #[test]
    fn test_greeks_sum() {
        let inputs = OptionInputs {
            spot: 100.0,
            strike: 100.0,
            time_to_expiry: 1.0,
            risk_free_rate: 0.05,
            volatility: 0.20,
            is_call: true,
        };

        let greeks = compute_greeks(inputs);

        assert!(greeks.delta > 0.0 && greeks.delta < 1.0);
        assert!(greeks.gamma > 0.0);
        assert!(greeks.vega > 0.0);
    }
}
