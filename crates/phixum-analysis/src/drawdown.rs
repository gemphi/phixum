//! Maximum peak-to-trough drawdown calculation.
//!
//! Evaluates portfolio equity trajectories to identify maximum percentage and
//! dollar losses, along with exact peak and trough timestamps/indices.
//! All operations are encapsulated in [`DrawdownAnalyzer`], following the Diem
//! convention that all public symbols belong to named types.
//!
//! # Architecture
//!
//! ```text
//! Equity Curve [V_0, V_1, ..., V_T]
//!   │
//!   ▼
//! Running Peak Tracker: P_t = max_{s ≤ t} V_s
//!   │
//!   ├─▶ Dollar Drawdown: DD_$(t) = P_t - V_t
//!   └─▶ Percentage Drawdown: DD_%(t) = (P_t - V_t) / P_t
//!   │
//!   ▼
//! DrawdownResult { max_dd_pct, max_dd_dollars, peak_index, trough_index }
//! ```

use serde::{Deserialize, Serialize};

/// Result structure for maximum peak-to-trough drawdown evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DrawdownResult {
    /// Maximum fractional drawdown ($DD \in [0.0, 1.0]$).
    pub max_drawdown_pct: f64,
    /// Maximum dollar loss between peak and subsequent trough.
    pub max_drawdown_dollars: f64,
    /// Time index of the historical peak prior to the maximum drawdown.
    pub peak_index: usize,
    /// Time index of the trough corresponding to the maximum drawdown.
    pub trough_index: usize,
}

/// Equity curve drawdown analysis engine.
pub struct DrawdownAnalyzer;

impl DrawdownAnalyzer {
    /// Computes the maximum peak-to-trough drawdown from an equity curve series.
    ///
    /// # Arguments
    ///
    /// - `equity_curve`: chronological slice of portfolio valuations ($V_t$).
    ///
    /// # Returns
    ///
    /// `Some(DrawdownResult)` with peak/trough indices and magnitudes, or `None` if empty.
    pub fn calculate_max_drawdown(equity_curve: &[f64]) -> Option<DrawdownResult> {
        if equity_curve.is_empty() {
            return None;
        }

        let mut peak = equity_curve[0];
        let mut peak_idx = 0;
        let mut max_dd_pct = 0.0;
        let mut max_dd_dollars = 0.0;
        let mut best_peak_idx = 0;
        let mut best_trough_idx = 0;

        for (i, &val) in equity_curve.iter().enumerate() {
            if val > peak {
                peak = val;
                peak_idx = i;
            }

            let dd_dollars = peak - val;
            let dd_pct = if peak > 0.0 { dd_dollars / peak } else { 0.0 };

            if dd_pct > max_dd_pct {
                max_dd_pct = dd_pct;
                max_dd_dollars = dd_dollars;
                best_peak_idx = peak_idx;
                best_trough_idx = i;
            }
        }

        Some(DrawdownResult {
            max_drawdown_pct: max_dd_pct,
            max_drawdown_dollars: max_dd_dollars,
            peak_index: best_peak_idx,
            trough_index: best_trough_idx,
        })
    }
}

// ── Backward-compatible convenience functions ───────────────────────

/// Computes maximum drawdown (delegates to [`DrawdownAnalyzer::calculate_max_drawdown`]).
#[inline]
pub fn calculate_max_drawdown(equity_curve: &[f64]) -> Option<DrawdownResult> {
    DrawdownAnalyzer::calculate_max_drawdown(equity_curve)
}
