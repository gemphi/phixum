//! Parallel Greeks aggregation engine inspired by Diem's Block-STM concurrency.
//!
//! Uses Rayon parallel iterators to perform independent, non-conflicting parallel
//! reductions across portfolio Greek contributions. All operations are encapsulated
//! in [`ParallelGreeksEngine`], following the Diem convention that all public symbols
//! belong to named types.
//!
//! # Concurrency Architecture
//!
//! ```text
//! OptionGreekValues Slice [g_1, g_2, ..., g_N]
//!   │
//!   ▼ (Rayon .par_iter())
//! Thread Pool Workers ──▶ Parallel Monoid Reduction (left + right)
//!   │
//!   ▼
//! PortfolioGreeks { greeks: TotalGreeks, pnl: 0.0, ts_event }
//! ```

use phixum_model::{OptionGreekValues, PortfolioGreeks};
use rayon::prelude::*;

/// Parallel portfolio risk aggregation engine.
pub struct ParallelGreeksEngine;

impl ParallelGreeksEngine {
    /// Computes aggregated portfolio Greek totals via parallel monoid reduction.
    ///
    /// # Arguments
    ///
    /// - `contributions`: slice of individual option position Greeks.
    /// - `ts_event`: event timestamp in nanoseconds.
    ///
    /// # Returns
    ///
    /// Total aggregated [`PortfolioGreeks`].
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
}

// ── Backward-compatible convenience functions ───────────────────────

/// Computes portfolio Greeks in parallel (delegates to [`ParallelGreeksEngine::compute_portfolio_greeks_parallel`]).
#[inline]
pub fn compute_portfolio_greeks_parallel(
    contributions: &[OptionGreekValues],
    ts_event: u64,
) -> PortfolioGreeks {
    ParallelGreeksEngine::compute_portfolio_greeks_parallel(contributions, ts_event)
}
