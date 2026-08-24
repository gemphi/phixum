//! phixum-analysis — Performance analysis, Sharpe, Sortino, Calmar ratios, Drawdowns, and Value-at-Risk / Expected Shortfall (CVaR).

pub mod ratios;
pub mod drawdown;
pub mod var;

pub use ratios::{sharpe_ratio, sortino_ratio, calmar_ratio};
pub use drawdown::{calculate_max_drawdown, DrawdownResult};
pub use var::{value_at_risk, expected_shortfall};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sharpe_and_sortino() {
        let returns = [0.01, 0.02, -0.005, 0.015, 0.03, -0.01];
        let rf = 0.0;
        let sharpe = sharpe_ratio(&returns, rf, 252.0).expect("valid sharpe");
        let sortino = sortino_ratio(&returns, rf, 252.0).expect("valid sortino");
        assert!(sharpe > 0.0);
        assert!(sortino > 0.0);
    }

    #[test]
    fn test_drawdown_calculation() {
        let equity = [100.0, 110.0, 105.0, 95.0, 115.0];
        let dd = calculate_max_drawdown(&equity).expect("valid drawdown");
        // Peak is 110.0, trough is 95.0 => dd is (110 - 95)/110 = 15/110 ≈ 0.13636
        assert!((dd.max_drawdown_pct - 0.13636).abs() < 1e-3);
    }
}
