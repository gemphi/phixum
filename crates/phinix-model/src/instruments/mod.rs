//! Instrument-related types for crypto options.
//!
//! This module contains the core instrument types including CryptoOption,
//! OptionKind, and InstrumentId, drawn from nautilus-model.

pub mod instrument_id;
pub mod option_kind;
pub mod crypto_option;

// Re-export key types for convenience
pub use instrument_id::InstrumentId;
pub use option_kind::OptionKind;
pub use crypto_option::CryptoOption;
