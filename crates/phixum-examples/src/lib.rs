//! phixum-examples — Suite of executable quantitative trading and backtesting examples.
//!
//! Provides comprehensive runnable examples mirroring the Nautilus Trader design patterns
//! for bar aggregation, clock stepping, portfolio ledger accounting, volatility indicators,
//! multi-strike options delta hedging, and multi-venue order execution.

pub mod runner {
    pub fn init_tracing() {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| "info".into()),
            )
            .try_init();
    }
}
