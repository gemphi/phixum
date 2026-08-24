//! Order request for submitting a new order.
//!
//! This module contains OrderRequest which contains all the information
//! needed to submit an order to an exchange.

use serde::{Deserialize, Serialize};
use super::order_type::OrderType;

/// Order request for submitting a new order.
///
/// Contains all the information needed to submit an order to an exchange.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderRequest {
    /// Instrument identifier
    pub instrument_id: crate::instruments::InstrumentId,
    
    /// Order side (buy/sell)
    pub side: crate::events::OrderSide,
    
    /// Order type (limit/market)
    pub order_type: OrderType,
    
    /// Order quantity
    pub quantity: f64,
    
    /// Order price (required for limit orders)
    pub price: Option<f64>,
    
    /// Priority for order processing (higher = more important)
    pub priority: u32,
}

impl OrderRequest {
    /// Create a new order request
    pub fn new(
        instrument_id: crate::instruments::InstrumentId,
        side: crate::events::OrderSide,
        order_type: OrderType,
        quantity: f64,
        price: Option<f64>,
        priority: u32,
    ) -> Self {
        Self {
            instrument_id,
            side,
            order_type,
            quantity,
            price,
            priority,
        }
    }
    
    /// Create a limit order
    pub fn limit(
        instrument_id: crate::instruments::InstrumentId,
        side: crate::events::OrderSide,
        quantity: f64,
        price: f64,
        priority: u32,
    ) -> Self {
        Self {
            instrument_id,
            side,
            order_type: OrderType::Limit,
            quantity,
            price: Some(price),
            priority,
        }
    }
    
    /// Create a market order
    pub fn market(
        instrument_id: crate::instruments::InstrumentId,
        side: crate::events::OrderSide,
        quantity: f64,
        priority: u32,
    ) -> Self {
        Self {
            instrument_id,
            side,
            order_type: OrderType::Market,
            quantity,
            price: None,
            priority,
        }
    }
    
    /// Check if this is a valid order request
    pub fn is_valid(&self) -> bool {
        if self.quantity <= 0.0 {
            return false;
        }
        
        if self.order_type.is_limit() && self.price.is_none() {
            return false;
        }
        
        if let Some(price) = self.price {
            if price <= 0.0 {
                return false;
            }
        }
        
        true
    }
    
    /// Get the notional value of the order
    pub fn notional(&self) -> Option<f64> {
        self.price.map(|price| self.quantity * price)
    }
}
