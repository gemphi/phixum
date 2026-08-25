---
id: strategy
title: Strategy
custom_edit_url: https://github.com/phixum/phixum/edit/latest/crates/phixum-strategy/README.md
---

The strategy component implements options market-making algorithms, parallel portfolio Greeks reduction, delta hedging, and risk circuit breakers.

## Overview

phixum-strategy is the intelligence center of the options trading engine:

* **Quote Engine** - Implements automated quoting around mid-IV plus half-spread, utilizing ML spread optimizations.
* **Option Chain Manager** - Maintains local views of option contracts grouped by expiry, tracking ATM strike updates.
* **Block-STM Greeks** - Computes massive portfolio Greek aggregates in parallel using a work-stealing system.
* **Delta Hedger** - Automated underlying delta hedging loops to keep aggregate risk delta-neutral.

## How is this module organized?

```
phixum-strategy/src
├── block_stm_greeks.rs    # Rayon-based parallel Greeks reduction
├── option_chain_manager.rs# Option contract expiry and ATM management
├── quote_engine.rs        # Market-making quote generation loops
├── vol_surface.rs         # Local interpolation over pricing surface
└── lib.rs                 # Re-exports and strategy traits
```

## Design Principles

* **Rayon Parallel Reduction**: To support pricing and aggregating Greeks across 500+ option strikes concurrently under the 10ms deadline, we offload math-heavy aggregation to a dedicated Rayon CPU pool using parallel reduction:
  ```rust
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
  ```
* **Lock-Free Evaluation**: The strategy loads the Option Chain and Portfolio Greeks snapshots using `ArcSwap::load()`, entirely avoiding lock contention against external WebSocket/gRPC writing tasks.

## Implementation Details

The `QuoteEngine` generates high-frequency bid/ask levels:

```rust
pub struct QuoteEngine {
    /// Lock-free Option Chain
    shared_chain: Arc<SharedChain>,
    /// Lock-free Portfolio Greeks
    shared_greeks: Arc<SharedGreeks>,
    /// Configured half-spread parameters
    half_spread: f64,
}
```
        
