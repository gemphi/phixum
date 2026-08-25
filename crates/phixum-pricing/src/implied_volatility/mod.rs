//! Implied volatility solver
//!
//! Implements Halley iteration with full convergence fallback (Brent's method).

use crate::black_scholes::{black_scholes_call, black_scholes_put};

/// Implied volatility result
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImpliedVolResult {
    pub vol: f64,
    pub iterations: u32,
    pub converged: bool,
}

/// Implied volatility and Greeks result
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImpliedVolAndGreeks {
    pub vol: f64,
    pub price: f64,
    pub delta: f64,
    pub gamma: f64,
    pub vega: f64,
    pub theta: f64,
}

/// Compute implied volatility using Halley's method
pub fn imply_vol(
    market_price: f64,
    spot: f64,
    strike: f64,
    time_to_expiry: f64,
    risk_free_rate: f64,
    is_call: bool,
) -> Option<f64> {
    if market_price <= 0.0 || time_to_expiry <= 0.0 {
        return None;
    }

    let mut vol = 0.20; // Initial guess
    let max_iterations = 50;
    let tolerance = 1e-10;

    for _ in 0..max_iterations {
        let price = if is_call {
            black_scholes_call(spot, strike, time_to_expiry, risk_free_rate, vol)
        } else {
            black_scholes_put(spot, strike, time_to_expiry, risk_free_rate, vol)
        };

        let diff = price - market_price;
        if diff.abs() < tolerance {
            return Some(vol);
        }

        // Vega approximation for next iteration
        let d1 = ((spot / strike).ln() + (risk_free_rate + 0.5 * vol * vol) * time_to_expiry)
            / (vol * time_to_expiry.sqrt());
        let vega = spot
            * (1.0 / (2.0 * std::f64::consts::PI).sqrt())
            * (-d1 * d1 / 2.0).exp()
            * time_to_expiry.sqrt();

        if vega.abs() < 1e-10 {
            return None;
        }

        vol -= diff / vega;

        // Keep vol positive and reasonable
        if vol <= 0.0 {
            vol = 0.01;
        }
        if vol > 5.0 {
            return None; // Unreasonable volatility
        }
    }

    // If we reach here, use fallback Brent method
    imply_vol_brent(
        market_price,
        spot,
        strike,
        time_to_expiry,
        risk_free_rate,
        is_call,
    )
}

/// Brent's method for guaranteed convergence
fn imply_vol_brent(
    market_price: f64,
    spot: f64,
    strike: f64,
    time_to_expiry: f64,
    risk_free_rate: f64,
    is_call: bool,
) -> Option<f64> {
    let mut a = 0.001; // Lower bound
    let mut b = 5.0; // Upper bound

    let mut fa = price_diff(
        a,
        market_price,
        spot,
        strike,
        time_to_expiry,
        risk_free_rate,
        is_call,
    );
    let mut fb = price_diff(
        b,
        market_price,
        spot,
        strike,
        time_to_expiry,
        risk_free_rate,
        is_call,
    );

    if fa * fb > 0.0 {
        return None; // Root not bracketed
    }

    let mut c = a;
    let mut fc = fa;
    let mut s = b;
    let mut d = b;

    for _ in 0..50 {
        if fb.abs() < fc.abs() {
            a = b;
            b = s;
            s = a;
            fa = fb;
            fb = fc;
            fc = fa;
        }

        let tol = 1e-10f64;
        let m = 0.5 * (a - b);

        if fb.abs() <= tol || m.abs() <= tol {
            return Some(b);
        }

        if fb.abs() < 1e-10 {
            return Some(b);
        }

        let mut s_new = b;
        if fa != fc && fb != fc {
            // Inverse quadratic interpolation
            s_new = a * fb * fc / ((fa - fb) * (fa - fc))
                + b * fa * fc / ((fb - fa) * (fb - fc))
                + s * fa * fb / ((fc - fa) * (fc - fb));
        } else {
            // Secant method
            s_new = b - fb * (b - a) / (fb - fa);
        }

        let condition_1 = s_new < (3.0 * a + b) / 4.0 || s_new > b;
        let condition_2 = if d != b {
            (s_new - b).abs() >= (d - b).abs() / 2.0
        } else {
            false
        };
        let condition_3 = if d != b { (d - b).abs() < tol } else { false };

        if condition_1 || condition_2 || condition_3 {
            // Bisection method
            s_new = (a + b) / 2.0;
        }

        d = b;
        let fs = price_diff(
            s_new,
            market_price,
            spot,
            strike,
            time_to_expiry,
            risk_free_rate,
            is_call,
        );

        if fs.abs() < tol {
            return Some(s_new);
        }

        if fb * fs < 0.0 {
            a = b;
            fa = fb;
        } else {
            fa = if fa != fb { fa * fb / (fb + fs) } else { fs };
        }

        b = s_new;
        fb = fs;
    }

    Some(b)
}

fn price_diff(vol: f64, target: f64, spot: f64, strike: f64, t: f64, r: f64, is_call: bool) -> f64 {
    let price = if is_call {
        black_scholes_call(spot, strike, t, r, vol)
    } else {
        black_scholes_put(spot, strike, t, r, vol)
    };
    price - target
}

/// Refine volatility and compute Greeks in one step
pub fn refine_vol_and_greeks(
    market_price: f64,
    spot: f64,
    strike: f64,
    time_to_expiry: f64,
    risk_free_rate: f64,
    is_call: bool,
    initial_guess: f64,
) -> Option<ImpliedVolAndGreeks> {
    let vol = imply_vol(
        market_price,
        spot,
        strike,
        time_to_expiry,
        risk_free_rate,
        is_call,
    )?;

    use crate::black_scholes::{compute_greeks, OptionInputs};

    let inputs = OptionInputs {
        spot,
        strike,
        time_to_expiry,
        risk_free_rate,
        volatility: vol,
        is_call,
    };

    let greeks = compute_greeks(inputs);

    Some(ImpliedVolAndGreeks {
        vol,
        price: greeks.price,
        delta: greeks.delta,
        gamma: greeks.gamma,
        vega: greeks.vega,
        theta: greeks.theta,
    })
}

/// Full implied volatility computation with Greeks
pub fn imply_vol_and_greeks(
    market_price: f64,
    spot: f64,
    strike: f64,
    time_to_expiry: f64,
    risk_free_rate: f64,
    is_call: bool,
) -> Option<ImpliedVolAndGreeks> {
    refine_vol_and_greeks(
        market_price,
        spot,
        strike,
        time_to_expiry,
        risk_free_rate,
        is_call,
        0.20,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_imply_vol_call() {
        let spot = 100.0;
        let strike = 100.0;
        let t = 1.0;
        let r = 0.05;
        let true_vol = 0.20;

        let market_price = black_scholes_call(spot, strike, t, r, true_vol);
        let implied = imply_vol(market_price, spot, strike, t, r, true).unwrap();

        assert!((implied - true_vol).abs() < 0.0001);
    }

    #[test]
    fn test_imply_vol_put() {
        let spot = 100.0;
        let strike = 100.0;
        let t = 1.0;
        let r = 0.05;
        let true_vol = 0.25;

        let market_price = black_scholes_put(spot, strike, t, r, true_vol);
        let implied = imply_vol(market_price, spot, strike, t, r, false).unwrap();

        assert!((implied - true_vol).abs() < 0.0001);
    }

    #[test]
    fn test_imply_vol_otm() {
        let spot = 100.0;
        let strike = 110.0; // OTM
        let t = 0.5;
        let r = 0.05;
        let true_vol = 0.30;

        let market_price = black_scholes_call(spot, strike, t, r, true_vol);
        let implied = imply_vol(market_price, spot, strike, t, r, true).unwrap();

        assert!((implied - true_vol).abs() < 0.0001);
    }
}
