/// Historical Value-at-Risk (VaR) at given confidence level (e.g. 0.95 or 0.99).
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

/// Historical Expected Shortfall (CVaR / Conditional Value-at-Risk).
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
