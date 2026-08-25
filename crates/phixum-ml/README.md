---
id: ml
title: ML
custom_edit_url: https://github.com/phixum/phixum/edit/latest/crates/phixum-ml/README.md
---

The ml component implements machine learning integration for volatility regime classification, automated spread optimization, model registry operations, and shadow mode simulation.

## Overview

phixum-ml incorporates intelligent predictive analytics into the high-frequency quoting loop:

* **Regime Classifier** - Evaluates market volatility states (Low, Medium, High Vol) using exchange DVOL feeds and pricing trends.
* **Spread Optimiser** - Predicts optimal bid/ask spreads to maximize quoting probability while keeping toxic risk exposure low.
* **Model Registry** - S3-backed and local filesystem storage version tracker for loading trained models dynamically.
* **Shadow Mode** - Spawns a lightweight actor executing trade-level decisions in parallel with the live system to audit predictions without deploying real capital.

## How is this module organized?

```
phixum-ml/src
├── regime.rs              # RegimeClassifier tracking Low/Medium/High Vol
├── spread.rs              # SpreadOptimiser predicting quoting half-spreads
├── registry.rs            # ModelRegistry managing weights and model promotions
├── shadow.rs              # ShadowMode actor auditing predictions live
├── features.rs            # Quantitative feature extractor
├── params.rs              # Machine learning strategy configurations
└── lib.rs                 # Re-exports and ML traits
```

## Design Invariants

* **Hourly Strategy Promotion**: The system uses a model registry setup. Models are retrained, pushed to S3, and evaluated. If the Sharpe ratio in simulation improves by >5% over the incumbent, the model is dynamically promoted to live quoting.
* **Zero-Block Hot Path**: Calculations use highly optimized matrices or tree weights with immediate inference. If inference takes more than 100 microseconds, it is skipped, and the platform falls back on static spread configurations.

## Shadow Mode Evaluation

Shadow mode evaluates the model by subscribing to live event streams and writing parallel results to a shadow-only WAL:

```rust
pub struct ShadowMode {
    /// Active ML model registry reference
    registry: Arc<ModelRegistry>,
    /// Simulated account state for paper audits
    shadow_account: AccountSummary,
}
```
        
