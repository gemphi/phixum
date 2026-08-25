---
id: model
title: Model
custom_edit_url: https://github.com/phixum/phixum/edit/latest/crates/phixum-model/README.md
---

The model component hosts all the core domain types shared across the phixum trading engine. This crate has no internal phixum dependencies and serves as the shared vocabulary of the system.

## Overview

phixum-model provides the foundational types for options trading:

* **Greek Types** - OptionGreekValues, BlackScholesGreeksResult, GreeksData, PortfolioGreeks with algebraic properties
* **Instrument Types** - CryptoOption, OptionKind, InstrumentId for trading instruments
* **Chain Types** - OptionChainSlice, OptionStrikeData, StrikeRange for option chain management
* **Event Types** - FillEvent, MarketDataTick, QuoteUpdate for system events
* **Order Types** - OrderRequest, OrderAmendment, OrderCancellation for order management

## How is this module organized?
```
    phixum-model/src
    ├── greeks/             # Greek-related types and traits
    │   ├── option_greeks.rs        # OptionGreekValues with algebraic operations
    │   ├── black_scholes_result.rs # BlackScholesGreeksResult
    │   ├── greeks_data.rs          # GreeksData with market context
    │   ├── portfolio_greeks.rs     # PortfolioGreeks aggregation
    │   └── has_greeks.rs          # HasGreeks trait
    ├── instruments/       # Instrument-related types
    │   ├── crypto_option.rs       # CryptoOption instrument definition
    │   ├── option_kind.rs         # OptionKind (Call/Put)
    │   └── instrument_id.rs       # InstrumentId wrapper
    ├── chain/             # Option chain types
    │   ├── option_chain_slice.rs  # OptionChainSlice for expiry data
    │   ├── option_strike_data.rs  # OptionStrikeData for market data
    │   └── strike_range.rs        # StrikeRange configuration
    ├── events/            # Event types
    │   ├── fill_event.rs          # FillEvent for trade execution
    │   ├── market_data_tick.rs    # MarketDataTick for price updates
    │   └── quote_update.rs        # QuoteUpdate for streaming quotes
    ├── orders/            # Order-related types
    │   ├── order_request.rs       # OrderRequest for new orders
    │   ├── order_amendment.rs     # OrderAmendment for modifications
    │   └── order_cancellation.rs  # OrderCancellation for cancellations
    └── lib.rs             # Module exports and re-exports
```

## Design Principles

* **No Internal Dependencies** - This crate has no phixum dependencies, making it the foundation of the system
* **Algebraic Properties** - Greek types support Add and Mul operations for portfolio aggregation
* **Serialization Ready** - All types implement Serialize/Deserialize for persistence
* **Type Safety** - Strong typing prevents common trading errors (e.g., confusing call/put)
* **Performance** - Types are designed for zero-copy operations where possible

## Usage

```rust
use phixum_model::{CryptoOption, OptionKind, OptionGreekValues};

// Create a BTC call option
let option = CryptoOption::new(
    InstrumentId::new("BTC-25DEC24-50000-C".to_string()),
    "BTC".to_string(),
    OptionKind::Call,
    50000.0,
    expiration_ns,
    2,
);

// Aggregate Greeks across positions
let total_greeks = greeks1 + greeks2 * quantity;
```
