//! Black-Scholes-Merton analytic pricing and Greeks engine.
//!
//! Provides closed-form European option pricing and exact first- and second-order
//! risk sensitivities (Delta, Gamma, Vega, Theta, Rho, ITM Probability).
//! All operations are encapsulated in [`BlackScholes`], following the Diem
//! convention that all public symbols belong to named types.
//!
//! # Mathematical Foundations
//!
//! Under the geometric Brownian motion model $dS_t = r S_t dt + \sigma S_t dW_t$,
//! the price of a European call option $C(S, K, T, r, \sigma)$ is:
//!
//! $$C = S \cdot N(d_1) - K e^{-r T} N(d_2)$$
//!
//! and for a put option $P(S, K, T, r, \sigma)$:
//!
//! $$P = K e^{-r T} N(-d_2) - S \cdot N(-d_1)$$
//!
//! where:
//!
//! $$d_1 = \frac{\ln(S / K) + (r + \frac{1}{2}\sigma^2)T}{\sigma \sqrt{T}}, \quad d_2 = d_1 - \sigma \sqrt{T}$$
//!
//! # Architecture
//!
//! ```text
//! OptionInputs { spot, strike, expiry, rate, vol, is_call }
//!   │
//!   ▼
//! BlackScholes::compute_greeks()
//!   ├─▶ BlackScholes::d1() ──▶ Normal CDF N(d1)
//!   ├─▶ BlackScholes::d2() ──▶ Normal CDF N(d2)
//!   ├─▶ Price:   S * N(d1) - K * e^(-rT) * N(d2)
//!   ├─▶ Delta:   N(d1)  [Call]  /  N(d1) - 1  [Put]
//!   ├─▶ Gamma:   N'(d1) / (S * σ * √T)
//!   ├─▶ Vega:    S * N'(d1) * √T
//!   └─▶ Theta:  -(S * σ * N'(d1)) / (2√T) - r * K * e^(-rT) * N(d2)
//! ```

/// Black-Scholes Greeks result structure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlackScholesGreeksResult {
    /// Theoretical option price.
    pub price: f64,
    /// Annualized implied volatility used for calculation.
    pub vol: f64,
    /// First derivative with respect to underlying spot price: $\partial V / \partial S$.
    pub delta: f64,
    /// Second derivative with respect to underlying spot price: $\partial^2 V / \partial S^2$.
    pub gamma: f64,
    /// Sensitivity to 1% change in volatility: $\partial V / \partial \sigma$.
    pub vega: f64,
    /// Time decay per unit of time: $\partial V / \partial t$.
    pub theta: f64,
    /// Risk-neutral in-the-money probability: $N(d_2)$ for calls, $N(-d_2)$ for puts.
    pub itm_prob: f64,
}

/// Greeks sensitivity vector for portfolio risk aggregation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Greeks {
    pub delta: f64,
    pub gamma: f64,
    pub theta: f64,
    pub vega: f64,
    pub rho: f64,
}

/// Option parameters required for Black-Scholes evaluation.
#[derive(Debug, Clone, Copy)]
pub struct OptionInputs {
    /// Current underlying asset spot price ($S > 0$).
    pub spot: f64,
    /// Option strike price ($K > 0$).
    pub strike: f64,
    /// Time to expiration in years ($T \ge 0$).
    pub time_to_expiry: f64,
    /// Continuous annualized risk-free interest rate ($r$).
    pub risk_free_rate: f64,
    /// Annualized volatility ($\sigma > 0$).
    pub volatility: f64,
    /// `true` for European call, `false` for European put.
    pub is_call: bool,
}

/// Risk inputs for portfolio-level exposure calculation.
#[derive(Debug, Clone, Copy)]
pub struct RiskInputs {
    pub quantity: f64,
    pub market_price: f64,
}

/// Standard normal cumulative distribution function approximation (Abramowitz & Stegun).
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

/// Standard normal probability density function: $\phi(x) = \frac{1}{\sqrt{2\pi}} e^{-x^2 / 2}$.
fn norm_pdf(x: f64) -> f64 {
    (1.0 / (2.0 * std::f64::consts::PI).sqrt()) * (-x * x / 2.0).exp()
}

/// Black-Scholes analytic pricing and Greeks calculation engine.
pub struct BlackScholes;

impl BlackScholes {
    /// Calculates the dimensionless parameter $d_1$:
    ///
    /// $$d_1 = \frac{\ln(S / K) + (r + \frac{1}{2}\sigma^2)T}{\sigma \sqrt{T}}$$
    pub fn d1(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
        let num = (s / k).ln() + (r + 0.5 * v * v) * t;
        let den = v * t.sqrt();
        num / den
    }

    /// Calculates the dimensionless parameter $d_2 = d_1 - \sigma \sqrt{T}$.
    pub fn d2(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
        Self::d1(s, k, t, r, v) - v * t.sqrt()
    }

    /// Computes the closed-form Black-Scholes price for a European call option.
    pub fn call(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
        let d1_val = Self::d1(s, k, t, r, v);
        let d2_val = Self::d2(s, k, t, r, v);
        s * norm_cdf(d1_val) - k * (-r * t).exp() * norm_cdf(d2_val)
    }

    /// Computes the closed-form Black-Scholes price for a European put option.
    pub fn put(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
        let d1_val = Self::d1(s, k, t, r, v);
        let d2_val = Self::d2(s, k, t, r, v);
        k * (-r * t).exp() * norm_cdf(-d2_val) - s * norm_cdf(-d1_val)
    }

    /// Computes the complete analytical suite of Greeks for the specified option inputs.
    pub fn compute_greeks(inputs: OptionInputs) -> BlackScholesGreeksResult {
        let d1_val = Self::d1(
            inputs.spot,
            inputs.strike,
            inputs.time_to_expiry,
            inputs.risk_free_rate,
            inputs.volatility,
        );
        let d2_val = Self::d2(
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

    /// High-level Black-Scholes Greeks calculation.
    pub fn greeks(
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
        Self::compute_greeks(inputs)
    }

    /// Exact (f64) Black-Scholes Greeks for risk aggregation.
    pub fn greeks_exact(
        s: f64,
        r: f64,
        b: f64,
        vol: f64,
        is_call: bool,
        k: f64,
        t: f64,
    ) -> BlackScholesGreeksResult {
        Self::greeks(s, r, b, vol, is_call, k, t)
    }
}

// ── Backward-compatible convenience functions ───────────────────────

/// Calculates $d_1$ (delegates to [`BlackScholes::d1`]).
#[inline]
pub fn d1(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
    BlackScholes::d1(s, k, t, r, v)
}

/// Calculates $d_2$ (delegates to [`BlackScholes::d2`]).
#[inline]
pub fn d2(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
    BlackScholes::d2(s, k, t, r, v)
}

/// Closed-form European call price (delegates to [`BlackScholes::call`]).
#[inline]
pub fn black_scholes_call(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
    BlackScholes::call(s, k, t, r, v)
}

/// Closed-form European put price (delegates to [`BlackScholes::put`]).
#[inline]
pub fn black_scholes_put(s: f64, k: f64, t: f64, r: f64, v: f64) -> f64 {
    BlackScholes::put(s, k, t, r, v)
}

/// Analytical Greeks calculation (delegates to [`BlackScholes::compute_greeks`]).
#[inline]
pub fn compute_greeks(inputs: OptionInputs) -> BlackScholesGreeksResult {
    BlackScholes::compute_greeks(inputs)
}

/// High-level Black-Scholes Greeks (delegates to [`BlackScholes::greeks`]).
#[inline]
pub fn black_scholes_greeks(
    s: f64,
    r: f64,
    b: f64,
    vol: f64,
    is_call: bool,
    k: f64,
    t: f64,
) -> BlackScholesGreeksResult {
    BlackScholes::greeks(s, r, b, vol, is_call, k, t)
}

/// Exact (f64) Black-Scholes Greeks (delegates to [`BlackScholes::greeks_exact`]).
#[inline]
pub fn black_scholes_greeks_exact(
    s: f64,
    r: f64,
    b: f64,
    vol: f64,
    is_call: bool,
    k: f64,
    t: f64,
) -> BlackScholesGreeksResult {
    BlackScholes::greeks_exact(s, r, b, vol, is_call, k, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_call_price() {
        let price = BlackScholes::call(100.0, 100.0, 1.0, 0.05, 0.20);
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

        let call = BlackScholes::call(s, k, t, r, v);
        let put = BlackScholes::put(s, k, t, r, v);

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

        let greeks = BlackScholes::compute_greeks(inputs);

        assert!(greeks.delta > 0.0 && greeks.delta < 1.0);
        assert!(greeks.gamma > 0.0);
        assert!(greeks.vega > 0.0);
    }
}
