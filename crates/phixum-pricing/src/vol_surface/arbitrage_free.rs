//! Arbitrage-free validation for volatility surfaces.
//!
//! Enforces:
//! 1. Calendar arbitrage free: Total variance w(k, t) = sigma^2 * t must be monotonically non-decreasing in t.
//! 2. Butterfly arbitrage free: Density g(k) = (1 - k*w'/(2w))^2 - (w'/4)*(1/w + 1/4) + w''/2 >= 0.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum ArbitrageViolation {
    #[error("Calendar arbitrage violation at strike {strike}: variance decreased from {var_earlier:.4} to {var_later:.4}")]
    CalendarArbitrage {
        strike: f64,
        var_earlier: f64,
        var_later: f64,
    },

    #[error("Butterfly arbitrage violation at strike {strike}, expiry {expiry}: negative risk-neutral density {density:.6}")]
    ButterflyArbitrage {
        strike: f64,
        expiry: f64,
        density: f64,
    },
}

/// Evaluates butterfly risk-neutral density from total implied variance w(k) = sigma^2 * t.
pub fn evaluate_butterfly_density(w: f64, dw_dk: f64, d2w_dk2: f64, k: f64) -> f64 {
    if w <= 1e-12 {
        return 0.0;
    }
    let term1 = 1.0 - (k * dw_dk) / (2.0 * w);
    let term2 = (dw_dk * dw_dk / 4.0) * (1.0 / w + 0.25);
    let term3 = d2w_dk2 / 2.0;

    term1 * term1 - term2 + term3
}
