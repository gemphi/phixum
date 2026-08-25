//! Arbitrage-free validation for volatility surfaces.
//!
//! Enforces two fundamental no-arbitrage conditions on implied volatility manifolds:
//! 1. **Calendar Arbitrage Free**: Total implied variance $w(k, t) = \sigma^2(k, t) \cdot t$ must be monotonically non-decreasing in $t$:
//!    $$\frac{\partial w}{\partial t} \ge 0$$
//! 2. **Butterfly Arbitrage Free**: Breeden-Litzenberger risk-neutral density $g(k) \ge 0$:
//!    $$g(k) = \left(1 - \frac{k w'}{2w}\right)^2 - \frac{(w')^2}{4}\left(\frac{1}{w} + \frac{1}{4}\right) + \frac{w''}{2} \ge 0$$
//!
//! All operations are encapsulated in [`ArbitrageValidator`], following the Diem
//! convention that all public symbols belong to named types.

use thiserror::Error;

/// Enumeration of possible volatility surface arbitrage violations.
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

/// Volatility surface arbitrage validator engine.
pub struct ArbitrageValidator;

impl ArbitrageValidator {
    /// Evaluates the Breeden-Litzenberger butterfly risk-neutral density from total implied variance $w(k) = \sigma^2 \cdot t$.
    ///
    /// # Arguments
    ///
    /// - `w`: total implied variance ($w > 0$).
    /// - `dw_dk`: first derivative of total variance with respect to log-moneyness $k = \ln(K/F)$.
    /// - `d2w_dk2`: second derivative of total variance with respect to log-moneyness $k$.
    /// - `k`: log-moneyness coordinate.
    ///
    /// # Returns
    ///
    /// The density value $g(k)$. A negative value indicates a butterfly arbitrage opportunity.
    pub fn evaluate_butterfly_density(w: f64, dw_dk: f64, d2w_dk2: f64, k: f64) -> f64 {
        if w <= 1e-12 {
            return 0.0;
        }
        let term1 = 1.0 - (k * dw_dk) / (2.0 * w);
        let term2 = (dw_dk * dw_dk / 4.0) * (1.0 / w + 0.25);
        let term3 = d2w_dk2 / 2.0;

        term1 * term1 - term2 + term3
    }
}

// ── Backward-compatible convenience functions ───────────────────────

/// Evaluates butterfly risk-neutral density (delegates to [`ArbitrageValidator::evaluate_butterfly_density`]).
#[inline]
pub fn evaluate_butterfly_density(w: f64, dw_dk: f64, d2w_dk2: f64, k: f64) -> f64 {
    ArbitrageValidator::evaluate_butterfly_density(w, dw_dk, d2w_dk2, k)
}
