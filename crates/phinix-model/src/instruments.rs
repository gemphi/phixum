//! Instrument-related types for crypto options.
//!
//! This module contains the core instrument types including CryptoOption,
//! OptionKind, and InstrumentId, drawn from nautilus-model.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Unique identifier for a trading instrument.
///
/// This represents the unique identifier used by exchanges to identify
/// a specific tradable instrument (e.g., "BTC-25DEC24-50000-C").
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct InstrumentId(String);

impl InstrumentId {
    /// Create a new InstrumentId
    pub fn new(id: String) -> Self {
        Self(id)
    }
    
    /// Get the string representation
    pub fn as_str(&self) -> &str {
        &self.0
    }
    
    /// Consume and return the inner String
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for InstrumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<String> for InstrumentId {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl From<&str> for InstrumentId {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
}

/// Option kind (call or put).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OptionKind {
    /// Call option
    Call,
    /// Put option
    Put,
}

impl OptionKind {
    /// Check if this is a call option
    pub fn is_call(&self) -> bool {
        matches!(self, OptionKind::Call)
    }
    
    /// Check if this is a put option
    pub fn is_put(&self) -> bool {
        matches!(self, OptionKind::Put)
    }
}

impl fmt::Display for OptionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OptionKind::Call => write!(f, "C"),
            OptionKind::Put => write!(f, "P"),
        }
    }
}

/// A crypto option instrument.
///
/// Represents a cryptocurrency option contract with all necessary metadata
/// for pricing and trading. This type is drawn from nautilus-model's CryptoOption.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CryptoOption {
    /// Unique instrument identifier
    pub id: InstrumentId,
    
    /// Underlying asset (e.g., "BTC", "ETH")
    pub underlying: String,
    
    /// Option kind (call or put)
    pub option_kind: OptionKind,
    
    /// Strike price
    pub strike_price: f64,
    
    /// Expiration timestamp (nanoseconds since epoch)
    pub expiration_ns: i64,
    
    /// Price precision (number of decimal places)
    pub price_precision: u8,
}

impl CryptoOption {
    /// Create a new CryptoOption
    pub fn new(
        id: InstrumentId,
        underlying: String,
        option_kind: OptionKind,
        strike_price: f64,
        expiration_ns: i64,
        price_precision: u8,
    ) -> Self {
        Self {
            id,
            underlying,
            option_kind,
            strike_price,
            expiration_ns,
            price_precision,
        }
    }
    
    /// Get the expiration date as a chrono::NaiveDate
    pub fn expiration_date(&self) -> chrono::NaiveDateTime {
        let timestamp = chrono::DateTime::from_timestamp(
            self.expiration_ns / 1_000_000_000,
            (self.expiration_ns % 1_000_000_000) as u32,
        );
        timestamp.map(|dt| dt.naive_utc()).unwrap_or_else(|| {
            chrono::NaiveDateTime::from_timestamp_opt(0, 0).unwrap()
        })
    }
    
    /// Calculate time to expiry in years from the given timestamp
    pub fn time_to_expiry_years(&self, from_timestamp_ns: i64) -> f64 {
        let time_to_expiry_ns = self.expiration_ns.saturating_sub(from_timestamp_ns);
        // Convert nanoseconds to years (365.25 days per year)
        time_to_expiry_ns as f64 / (365.25 * 24.0 * 3600.0 * 1_000_000_000.0)
    }
    
    /// Check if the option is expired at the given timestamp
    pub fn is_expired(&self, timestamp_ns: i64) -> bool {
        timestamp_ns >= self.expiration_ns
    }
    
    /// Format the option symbol in a standard format
    pub fn format_symbol(&self) -> String {
        format!(
            "{}-{}-{}-{}",
            self.underlying,
            self.expiration_date().format("%d%b%y").to_uppercase(),
            self.strike_price,
            self.option_kind
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDateTime;

    #[test]
    fn test_instrument_id() {
        let id = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        assert_eq!(id.as_str(), "BTC-25DEC24-50000-C");
        assert_eq!(id.to_string(), "BTC-25DEC24-50000-C");
        
        let id_from_str: InstrumentId = "ETH-25DEC24-3000-P".into();
        assert_eq!(id_from_str.as_str(), "ETH-25DEC24-3000-P");
    }

    #[test]
    fn test_option_kind() {
        let call = OptionKind::Call;
        let put = OptionKind::Put;
        
        assert!(call.is_call());
        assert!(!call.is_put());
        assert!(!put.is_call());
        assert!(put.is_put());
        
        assert_eq!(call.to_string(), "C");
        assert_eq!(put.to_string(), "P");
    }

    #[test]
    fn test_crypto_option() {
        let id = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        let option = CryptoOption::new(
            id.clone(),
            "BTC".to_string(),
            OptionKind::Call,
            50000.0,
            1765680000000000000, // 2024-12-25 00:00:00 UTC in nanoseconds
            2,
        );
        
        assert_eq!(option.id, id);
        assert_eq!(option.underlying, "BTC");
        assert_eq!(option.option_kind, OptionKind::Call);
        assert_eq!(option.strike_price, 50000.0);
        assert_eq!(option.price_precision, 2);
    }

    #[test]
    fn test_time_to_expiry() {
        let expiration_ns = 1765680000000000000; // 2024-12-25 00:00:00 UTC
        let current_ns = 1734048000000000000; // 2024-12-12 00:00:00 UTC
        
        let option = CryptoOption::new(
            InstrumentId::new("BTC-25DEC24-50000-C".to_string()),
            "BTC".to_string(),
            OptionKind::Call,
            50000.0,
            expiration_ns,
            2,
        );
        
        let tte = option.time_to_expiry_years(current_ns);
        // Should be approximately 13 days = 13/365.25 years
        assert!((tte - 13.0 / 365.25).abs() < 0.001);
    }

    #[test]
    fn test_is_expired() {
        let expiration_ns = 1765680000000000000; // 2024-12-25 00:00:00 UTC
        let before_ns = 1734048000000000000; // 2024-12-12 00:00:00 UTC
        let after_ns = 1765766400000000000; // 2024-12-26 00:00:00 UTC
        
        let option = CryptoOption::new(
            InstrumentId::new("BTC-25DEC24-50000-C".to_string()),
            "BTC".to_string(),
            OptionKind::Call,
            50000.0,
            expiration_ns,
            2,
        );
        
        assert!(!option.is_expired(before_ns));
        assert!(option.is_expired(after_ns));
        assert!(option.is_expired(expiration_ns));
    }

    #[test]
    fn test_format_symbol() {
        let option = CryptoOption::new(
            InstrumentId::new("BTC-25DEC24-50000-C".to_string()),
            "BTC".to_string(),
            OptionKind::Call,
            50000.0,
            1765680000000000000, // 2024-12-25
            2,
        );
        
        let symbol = option.format_symbol();
        assert_eq!(symbol, "BTC-25DEC24-50000-C");
    }
}
