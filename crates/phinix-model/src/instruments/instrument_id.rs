//! Unique identifier for a trading instrument.
//!
//! This module contains InstrumentId which represents the unique identifier
//! used by exchanges to identify a specific tradable instrument.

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instrument_id_creation() {
        let id = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        assert_eq!(id.as_str(), "BTC-25DEC24-50000-C");
        assert_eq!(id.to_string(), "BTC-25DEC24-50000-C");
    }

    #[test]
    fn test_instrument_id_from_string() {
        let id: InstrumentId = "ETH-25DEC24-3000-P".into();
        assert_eq!(id.as_str(), "ETH-25DEC24-3000-P");
    }

    #[test]
    fn test_instrument_id_from_str() {
        let id: InstrumentId = "BTC-25DEC24-50000-C".into();
        assert_eq!(id.as_str(), "BTC-25DEC24-50000-C");
    }

    #[test]
    fn test_instrument_id_into_string() {
        let id = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        let string = id.into_string();
        assert_eq!(string, "BTC-25DEC24-50000-C");
    }

    #[test]
    fn test_instrument_id_equality() {
        let id1 = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        let id2 = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        let id3 = InstrumentId::new("BTC-25DEC24-50000-P".to_string());
        
        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_instrument_id_hash() {
        use std::collections::HashMap;
        
        let id1 = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        let id2 = InstrumentId::new("ETH-25DEC24-3000-P".to_string());
        
        let mut map = HashMap::new();
        map.insert(id1.clone(), "BTC Call");
        map.insert(id2.clone(), "ETH Put");
        
        assert_eq!(map.get(&id1), Some(&"BTC Call"));
        assert_eq!(map.get(&id2), Some(&"ETH Put"));
    }
}
