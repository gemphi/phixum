//! Value-at-Risk (VaR) and Expected Shortfall (CVaR) tail risk calculations.
//!
//! Provides non-parametric historical simulation methods for downside risk assessment.
//! All operations are encapsulated in [`RiskMetrics`], following the Diem
//! convention that all public symbols belong to named types.
//!
//! # Mathematical Definitions
//!
//! - **Historical Value-at-Risk ($\text{VaR}_\alpha$)**:
//!   The $(1 - \alpha)$-quantile of the return loss distribution:
//!   $$\text{VaR}_\alpha(X) = -\inf \{ x \in \mathbb{R} : P(X \le x) > 1 - \alpha \}$$
//!
//! - **Expected Shortfall ($\text{ES}_\alpha$ / $\text{CVaR}_\alpha$)**:
//!   The conditional expectation of loss exceeding $\text{VaR}_\alpha$:
//!   $$\text{ES}_\alpha(X) = -\mathbb{E}[X \mid X \le -\text{VaR}_\alpha(X)]$$
//!
//! # Architecture
//!
//! ```text
//! Historical Return Series [r_1, r_2, ..., r_N]
//!   │
//!   ▼ (Ascending Sort)
//! Sorted Returns: [worst_loss, ..., best_gain]
//!   │
//!   ├─▶ RiskMetrics::value_at_risk()      ──▶ Index: ⌊(1 - α) * N⌋
//!   └─▶ RiskMetrics::expected_shortfall() ──▶ Mean of Tail: [0 .. ⌈(1 - α) * N⌉]
//! ```

/// Non-parametric tail risk evaluation engine.
pub struct RiskMetrics;

impl RiskMetrics {
    /// Computes the historical Value-at-Risk (VaR) at the specified confidence level (e.g. 0.95 or 0.99).
    ///
    /// # Arguments
    ///
    /// - `returns`: slice of historical period returns.
    /// - `confidence`: confidence probability $\alpha \in (0.0, 1.0)$.
    ///
    /// # Returns
    ///
    /// `Some(loss)` as a positive magnitude representing the potential loss, or `None` if `returns` is empty.
    pub fn value_at_risk(returns: &[f64], confidence: f64) -> Option<f64> {
        if returns.is_empty() || confidence <= 0.0 || confidence >= 1.0 {
            return None;
        }

        let mut sorted = returns.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let index = ((1.0 - confidence) * sorted.len() as f64).floor() as usize;
        let var = sorted[index.min(sorted.len() - 1)];
        Some(-var) // Return positive loss value
    }

    /// Computes the historical Expected Shortfall (CVaR / Conditional Value-at-Risk).
    ///
    /// Calculates the arithmetic mean of all losses exceeding the $(1 - \alpha)$-quantile.
    pub fn expected_shortfall(returns: &[f64], confidence: f64) -> Option<f64> {
        if returns.is_empty() || confidence <= 0.0 || confidence >= 1.0 {
            return None;
        }

        let mut sorted = returns.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let cutoff_index = ((1.0 - confidence) * sorted.len() as f64).ceil() as usize;
        let tail = &sorted[..cutoff_index.max(1).min(sorted.len())];

        let mean_loss = tail.iter().sum::<f64>() / tail.len() as f64;
        Some(-mean_loss)
    }
}

// ── Backward-compatible convenience functions ───────────────────────

/// Historical Value-at-Risk (delegates to [`RiskMetrics::value_at_risk`]).
#[inline]
pub fn value_at_risk(returns: &[f64], confidence: f64) -> Option<f64> {
    RiskMetrics::value_at_risk(returns, confidence)
}

/// Historical Expected Shortfall (delegates to [`RiskMetrics::expected_shortfall`]).
#[inline]
pub fn expected_shortfall(returns: &[f64], confidence: f64) -> Option<f64> {
    RiskMetrics::expected_shortfall(returns, confidence)
}
