//! A crypto option instrument.
//!
//! This module contains CryptoOption which represents a cryptocurrency
//! option contract with all necessary metadata for pricing and trading.

use serde::{Deserialize, Serialize};
use super::{instrument_id::InstrumentId, option_kind::OptionKind};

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
    
    /// Get the expiration date as a chrono::NaiveDateTime
    pub fn expiration_date(&self) -> chrono::NaiveDateTime {
        let timestamp = chrono::DateTime::from_timestamp(
            self.expiration_ns / 1_000_000_000,
            (self.expiration_ns % 1_000_000_000) as u32,
        );
        timestamp.map(|dt| dt.naive_utc()).unwrap_or_else(|| {
            chrono::DateTime::from_timestamp(0, 0).unwrap().naive_utc()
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
            self.expiration_date().format("%d%b%y").to_string().to_uppercase(),
            self.strike_price,
            self.option_kind
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crypto_option_creation() {
        let id = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        let option = CryptoOption::new(
            id.clone(),
            "BTC".to_string(),
            OptionKind::Call,
            50000.0,
            1735084800000000000, // 2024-12-25 00:00:00 UTC in nanoseconds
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
        let expiration_ns = 1735084800000000000; // 2024-12-25 00:00:00 UTC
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
        // Should be approximately 12 days = 12/365.25 years
        assert!((tte - 12.0 / 365.25).abs() < 0.001);
    }

    #[test]
    fn test_is_expired() {
        let expiration_ns = 1735084800000000000; // 2024-12-25 00:00:00 UTC
        let before_ns = 1734048000000000000; // 2024-12-12 00:00:00 UTC
        let after_ns = 1735171200000000000; // 2024-12-26 00:00:00 UTC
        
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
            1735084800000000000, // 2024-12-25
            2,
        );
        
        let symbol = option.format_symbol();
        assert_eq!(symbol, "BTC-25DEC24-50000-C");
    }

    #[test]
    fn test_crypto_option_put() {
        let option = CryptoOption::new(
            InstrumentId::new("BTC-25DEC24-50000-P".to_string()),
            "BTC".to_string(),
            OptionKind::Put,
            50000.0,
            1735084800000000000,
            2,
        );
        
        assert_eq!(option.option_kind, OptionKind::Put);
        assert!(option.option_kind.is_put());
        assert!(!option.option_kind.is_call());
    }
}
