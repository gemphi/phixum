//! Performance Ratio Calculations.
//!
//! Provides Sharpe Ratio, Sortino Downside Ratio, and Calmar Maximum Drawdown Ratio.

/// Annualized Sharpe Ratio calculation from period returns.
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

/// Annualized Sortino Ratio calculation using downside deviation.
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

/// Calmar Ratio calculation (Annualized Return / Max Drawdown).
pub fn calmar_ratio(annualized_return: f64, max_drawdown_pct: f64) -> Option<f64> {
    if max_drawdown_pct <= 1e-12 {
        return None;
    }
    Some(annualized_return / max_drawdown_pct)
}
