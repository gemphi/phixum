use serde::{Deserialize, Serialize};

/// Result structure for Drawdown metrics.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DrawdownResult {
    pub max_drawdown_pct: f64,
    pub max_drawdown_dollars: f64,
    pub peak_index: usize,
    pub trough_index: usize,
}

/// Computes maximum peak-to-trough drawdown from an equity curve.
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
