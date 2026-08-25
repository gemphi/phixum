use phixum_model::{OptionGreekValues, PortfolioGreeks};
use rayon::prelude::*;

/// Computes portfolio Greek totals with independent parallel reductions.
pub fn compute_portfolio_greeks_parallel(
    contributions: &[OptionGreekValues],
    ts_event: u64,
) -> PortfolioGreeks {
    let greeks = contributions
        .par_iter()
        .copied()
        .reduce(OptionGreekValues::default, |left, right| left + right);

    PortfolioGreeks {
        greeks,
        pnl: 0.0,
        ts_event: ts_event as i64,
    }
}
