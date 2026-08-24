//! Side of a trade or order.
//!
//! This module contains OrderSide which represents whether an order
//! is a buy or sell order.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Side of a trade or order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrderSide {
    /// Buy side
    Buy,
    /// Sell side
    Sell,
}

impl OrderSide {
    /// Check if this is a buy order
    pub fn is_buy(&self) -> bool {
        matches!(self, OrderSide::Buy)
    }
    
    /// Check if this is a sell order
    pub fn is_sell(&self) -> bool {
        matches!(self, OrderSide::Sell)
    }
    
    /// Get the sign for position calculations (+1 for buy, -1 for sell)
    pub fn sign(&self) -> f64 {
        match self {
            OrderSide::Buy => 1.0,
            OrderSide::Sell => -1.0,
        }
    }
    
    /// Get the opposite side
    pub fn opposite(&self) -> Self {
        match self {
            OrderSide::Buy => OrderSide::Sell,
            OrderSide::Sell => OrderSide::Buy,
        }
    }
}

impl fmt::Display for OrderSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderSide::Buy => write!(f, "BUY"),
            OrderSide::Sell => write!(f, "SELL"),
        }
    }
}
