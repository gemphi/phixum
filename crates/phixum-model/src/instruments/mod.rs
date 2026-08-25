//! Instrument-related types for crypto options.
//!
//! This module contains the core instrument types including CryptoOption,
//! OptionKind, and InstrumentId, drawn from nautilus-model.

pub mod crypto_option;
pub mod instrument_id;
pub mod option_kind;

// Re-export key types for convenience
pub use crypto_option::CryptoOption;
pub use instrument_id::InstrumentId;
pub use option_kind::OptionKind;
