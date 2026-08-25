//! Risk-adjusted performance ratio calculations.
//!
//! Provides Sharpe Ratio, Sortino Downside Ratio, and Calmar Maximum Drawdown Ratio.
//! All operations are encapsulated in [`PerformanceRatios`], following the Diem
//! convention that all public symbols belong to named types.
//!
//! # Mathematical Definitions
//!
//! - **Sharpe Ratio**:
//!   $$\text{Sharpe} = \frac{\mathbb{E}[R - R_f]}{\sigma(R)} \cdot \sqrt{A}$$
//!
//! - **Sortino Ratio**:
//!   $$\text{Sortino} = \frac{\mathbb{E}[R - R_{\text{target}}]}{\sigma_{\text{downside}}(R)} \cdot \sqrt{A}, \quad \sigma_{\text{downside}} = \sqrt{\frac{1}{N-1}\sum_{R_i < R_{\text{target}}} (R_i - R_{\text{target}})^2}$$
//!
//! - **Calmar Ratio**:
//!   $$\text{Calmar} = \frac{R_{\text{annualized}}}{\text{MaxDrawdown}}$$
//!
//! # Architecture
//!
//! ```text
//! Periodic Return Series [r_1, r_2, ..., r_N]
//!   │
//!   ├─▶ PerformanceRatios::sharpe_ratio()   ──▶ Excess Return / Total Volatility
//!   ├─▶ PerformanceRatios::sortino_ratio()  ──▶ Excess Return / Downside Semivariance
//!   └─▶ PerformanceRatios::calmar_ratio()   ──▶ Annual Return / Peak-to-Trough Drawdown
//! ```

/// Performance ratio calculation engine.
pub struct PerformanceRatios;

impl PerformanceRatios {
    /// Computes the annualized Sharpe Ratio from periodic returns.
    ///
    /// # Arguments
    ///
    /// - `returns`: slice of period return observations (e.g. daily returns).
    /// - `risk_free_rate`: annualized risk-free rate.
    /// - `annualization_factor`: number of periods per year (e.g. 252.0 for equities, 365.25 for crypto).
    ///
    /// # Returns
    ///
    /// `Some(sharpe)` if variance > 0 and `returns.len() >= 2`, otherwise `None`.
    pub fn sharpe_ratio(
        returns: &[f64],
        risk_free_rate: f64,
        annualization_factor: f64,
    ) -> Option<f64> {
        if returns.len() < 2 {
            return None;
        }

        let n = returns.len() as f64;
        let mean = returns.iter().sum::<f64>() / n;
        let excess_mean = mean - (risk_free_rate / annualization_factor);

        let variance = returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / (n - 1.0);
        let std_dev = variance.sqrt();

        if std_dev <= 1e-12 {
            return None;
        }

        Some((excess_mean / std_dev) * annualization_factor.sqrt())
    }

    /// Computes the annualized Sortino Ratio from periodic returns using downside deviation.
    ///
    /// # Arguments
    ///
    /// - `returns`: slice of period return observations.
    /// - `target_return`: annualized minimum acceptable return (MAR).
    /// - `annualization_factor`: periods per year.
    ///
    /// # Returns
    ///
    /// `Some(sortino)` if downside deviation > 0 and `returns.len() >= 2`, otherwise `None`.
    pub fn sortino_ratio(
        returns: &[f64],
        target_return: f64,
        annualization_factor: f64,
    ) -> Option<f64> {
        if returns.len() < 2 {
            return None;
        }

        let n = returns.len() as f64;
        let mean = returns.iter().sum::<f64>() / n;
        let excess_mean = mean - (target_return / annualization_factor);

        let downside_variance = returns
            .iter()
            .map(|&r| {
                if r < target_return {
                    (r - target_return).powi(2)
                } else {
                    0.0
                }
            })
            .sum::<f64>()
            / (n - 1.0);

        let downside_dev = downside_variance.sqrt();
        if downside_dev <= 1e-12 {
            return None;
        }

        Some((excess_mean / downside_dev) * annualization_factor.sqrt())
    }

    /// Computes the Calmar Ratio: `Annualized Return / Max Drawdown`.
    pub fn calmar_ratio(annualized_return: f64, max_drawdown_pct: f64) -> Option<f64> {
        if max_drawdown_pct <= 1e-12 {
            return None;
        }
        Some(annualized_return / max_drawdown_pct)
    }
}

// ── Backward-compatible convenience functions ───────────────────────

/// Annualized Sharpe Ratio (delegates to [`PerformanceRatios::sharpe_ratio`]).
#[inline]
pub fn sharpe_ratio(
    returns: &[f64],
    risk_free_rate: f64,
    annualization_factor: f64,
) -> Option<f64> {
    PerformanceRatios::sharpe_ratio(returns, risk_free_rate, annualization_factor)
}

/// Annualized Sortino Ratio (delegates to [`PerformanceRatios::sortino_ratio`]).
#[inline]
pub fn sortino_ratio(
    returns: &[f64],
    target_return: f64,
    annualization_factor: f64,
) -> Option<f64> {
    PerformanceRatios::sortino_ratio(returns, target_return, annualization_factor)
}

/// Calmar Ratio (delegates to [`PerformanceRatios::calmar_ratio`]).
#[inline]
pub fn calmar_ratio(annualized_return: f64, max_drawdown_pct: f64) -> Option<f64> {
    PerformanceRatios::calmar_ratio(annualized_return, max_drawdown_pct)
}
