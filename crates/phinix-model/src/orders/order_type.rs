//! Order type for limit vs market orders.
//!
//! This module contains OrderType which distinguishes between
//! limit and market orders.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Order type for limit vs market orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrderType {
    /// Limit order (specify price)
    Limit,
    /// Market order (execute at best available price)
    Market,
}

impl OrderType {
    /// Check if this is a limit order
    pub fn is_limit(&self) -> bool {
        matches!(self, OrderType::Limit)
    }
    
    /// Check if this is a market order
    pub fn is_market(&self) -> bool {
        matches!(self, OrderType::Market)
    }
}

impl fmt::Display for OrderType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderType::Limit => write!(f, "LIMIT"),
            OrderType::Market => write!(f, "MARKET"),
        }
    }
}
