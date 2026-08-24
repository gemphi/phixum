//! Option kind (call or put).
//!
//! This module contains OptionKind which represents whether an option
//! is a call or put option.

use serde::{Deserialize, Serialize};
use std::fmt;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_option_kind_creation() {
        let call = OptionKind::Call;
        let put = OptionKind::Put;
        
        assert!(call.is_call());
        assert!(!call.is_put());
        assert!(!put.is_call());
        assert!(put.is_put());
    }

    #[test]
    fn test_option_kind_display() {
        let call = OptionKind::Call;
        let put = OptionKind::Put;
        
        assert_eq!(call.to_string(), "C");
        assert_eq!(put.to_string(), "P");
    }

    #[test]
    fn test_option_kind_equality() {
        let call1 = OptionKind::Call;
        let call2 = OptionKind::Call;
        let put = OptionKind::Put;
        
        assert_eq!(call1, call2);
        assert_ne!(call1, put);
    }

    #[test]
    fn test_option_kind_hash() {
        use std::collections::HashMap;
        
        let mut map = HashMap::new();
        map.insert(OptionKind::Call, "Call Option");
        map.insert(OptionKind::Put, "Put Option");
        
        assert_eq!(map.get(&OptionKind::Call), Some(&"Call Option"));
        assert_eq!(map.get(&OptionKind::Put), Some(&"Put Option"));
    }

    #[test]
    fn test_option_kind_copy() {
        let call = OptionKind::Call;
        let call_copy = call;
        
        assert_eq!(call, call_copy);
        assert!(call_copy.is_call());
    }
}
