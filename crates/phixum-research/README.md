---
id: research
title: Research
custom_edit_url: https://github.com/phixum/phixum/edit/latest/crates/phixum-research/README.md
---

The research component provides a command-line interface (CLI) for quantitative backtesting, strategy simulation, and model training.

## Overview

phixum-research bridges quantitative analysis and live market-making execution:

* **Backtest Simulator** - Reads historical CSV or Parquet files of options ticks, replays them into the in-memory matching engine, and generates trade metrics (Sharpe ratio, max drawdown, fills analysis).
* **Model Trainer** - Extracts features from historic data and trains regression models for spread optimization and classification.

## How is this module organized?

```
phixum-research/src
├── main.rs                # Research CLI entry point and commands
└── Cargo.toml             # Dependencies (including LightGBM and statistics)
```

## Features

* **LightGBM Training**: Integrates with the generic LightGBM C-API bindings to train fast decision trees directly in Rust.
* **Deterministic Replay**: Guarantees bit-wise identical execution when replaying trades by controlling seed values and using static latency models in the in-memory matching core.

## Usage

Run backtest simulations with the research CLI:

```bash
cargo run --release -p phixum-research -- \
    --historical-path ./data/ticks-2024-Q1.parquet \
    --initial-balance 100000.0 \
    --strategy delta-neutral-mm
```
        
