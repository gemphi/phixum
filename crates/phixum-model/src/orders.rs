//! Order-related types for the trading system.
//!
//! This module contains order request types, order types, and related
//! order management types.

use crate::instruments::InstrumentId;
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

/// Order request for submitting a new order.
///
/// Contains all the information needed to submit an order to an exchange.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderRequest {
    /// Instrument identifier
    pub instrument_id: InstrumentId,
    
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
        instrument_id: InstrumentId,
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
        instrument_id: InstrumentId,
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
        instrument_id: InstrumentId,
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
    
    /// Create a new order with updated price
    pub fn with_price(&self, new_price: f64) -> Self {
        Self {
            price: Some(new_price),
            ..self.clone()
        }
    }
    
    /// Create a new order with updated quantity
    pub fn with_quantity(&self, new_quantity: f64) -> Self {
        Self {
            quantity: new_quantity,
            ..self.clone()
        }
    }
}

/// Order status tracking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrderStatus {
    /// Order is pending submission
    Pending,
    /// Order has been submitted to exchange
    Submitted,
    /// Order is partially filled
    PartiallyFilled,
    /// Order is completely filled
    Filled,
    /// Order has been cancelled
    Cancelled,
    /// Order was rejected by exchange
    Rejected,
}

impl OrderStatus {
    /// Check if the order is active (can still be filled)
    pub fn is_active(&self) -> bool {
        matches!(self, OrderStatus::Submitted | OrderStatus::PartiallyFilled)
    }
    
    /// Check if the order is complete (no further action possible)
    pub fn is_complete(&self) -> bool {
        matches!(self, OrderStatus::Filled | OrderStatus::Cancelled | OrderStatus::Rejected)
    }
    
    /// Check if the order has been filled (partially or completely)
    pub fn is_filled(&self) -> bool {
        matches!(self, OrderStatus::PartiallyFilled | OrderStatus::Filled)
    }
}

impl fmt::Display for OrderStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderStatus::Pending => write!(f, "PENDING"),
            OrderStatus::Submitted => write!(f, "SUBMITTED"),
            OrderStatus::PartiallyFilled => write!(f, "PARTIALLY_FILLED"),
            OrderStatus::Filled => write!(f, "FILLED"),
            OrderStatus::Cancelled => write!(f, "CANCELLED"),
            OrderStatus::Rejected => write!(f, "REJECTED"),
        }
    }
}

/// Order amendment request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderAmendment {
    /// Client order ID to amend
    pub client_order_id: uuid::Uuid,
    
    /// New price (optional)
    pub new_price: Option<f64>,
    
    /// New quantity (optional)
    pub new_quantity: Option<f64>,
}

impl OrderAmendment {
    /// Create a new order amendment
    pub fn new(client_order_id: uuid::Uuid) -> Self {
        Self {
            client_order_id,
            new_price: None,
            new_quantity: None,
        }
    }
    
    /// Set the new price
    pub fn with_price(mut self, price: f64) -> Self {
        self.new_price = Some(price);
        self
    }
    
    /// Set the new quantity
    pub fn with_quantity(mut self, quantity: f64) -> Self {
        self.new_quantity = Some(quantity);
        self
    }
    
    /// Check if this amendment has any changes
    pub fn has_changes(&self) -> bool {
        self.new_price.is_some() || self.new_quantity.is_some()
    }
}

/// Order cancellation request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderCancellation {
    /// Client order ID to cancel
    pub client_order_id: uuid::Uuid,
    
    /// Reason for cancellation (optional)
    pub reason: Option<String>,
}

impl OrderCancellation {
    /// Create a new order cancellation
    pub fn new(client_order_id: uuid::Uuid) -> Self {
        Self {
            client_order_id,
            reason: None,
        }
    }
    
    /// Create a cancellation with a reason
    pub fn with_reason(client_order_id: uuid::Uuid, reason: String) -> Self {
        Self {
            client_order_id,
            reason: Some(reason),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::OrderSide;

    #[test]
    fn test_order_type() {
        let limit = OrderType::Limit;
        let market = OrderType::Market;
        
        assert!(limit.is_limit());
        assert!(!limit.is_market());
        assert!(!market.is_limit());
        assert!(market.is_market());
        
        assert_eq!(limit.to_string(), "LIMIT");
        assert_eq!(market.to_string(), "MARKET");
    }

    #[test]
    fn test_order_request() {
        let instrument_id = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        
        let limit_order = OrderRequest::limit(
            instrument_id.clone(),
            OrderSide::Buy,
            1.0,
            50000.0,
            10,
        );
        
        assert_eq!(limit_order.instrument_id, instrument_id);
        assert_eq!(limit_order.side, OrderSide::Buy);
        assert!(limit_order.order_type.is_limit());
        assert_eq!(limit_order.quantity, 1.0);
        assert_eq!(limit_order.price, Some(50000.0));
        assert_eq!(limit_order.priority, 10);
        assert!(limit_order.is_valid());
        assert_eq!(limit_order.notional(), Some(50000.0));
        
        let market_order = OrderRequest::market(
            instrument_id.clone(),
            OrderSide::Sell,
            1.0,
            10,
        );
        
        assert!(market_order.order_type.is_market());
        assert_eq!(market_order.price, None);
        assert!(market_order.is_valid());
        assert_eq!(market_order.notional(), None);
    }

    #[test]
    fn test_order_request_validation() {
        let instrument_id = InstrumentId::new("BTC-25DEC24-50000-C".to_string());
        
        // Invalid: zero quantity
        let invalid_qty = OrderRequest::limit(
            instrument_id.clone(),
            OrderSide::Buy,
            0.0,
            50000.0,
            10,
        );
        assert!(!invalid_qty.is_valid());
        
        // Invalid: negative quantity
        let negative_qty = OrderRequest::limit(
            instrument_id.clone(),
            OrderSide::Buy,
            -1.0,
            50000.0,
            10,
        );
        assert!(!negative_qty.is_valid());
        
        // Invalid: limit order without price
        let no_price = OrderRequest::new(
            instrument_id.clone(),
            OrderSide::Buy,
            OrderType::Limit,
            1.0,
            None,
            10,
        );
        assert!(!no_price.is_valid());
        
        // Invalid: negative price
        let negative_price = OrderRequest::limit(
            instrument_id.clone(),
            OrderSide::Buy,
            1.0,
            -50000.0,
            10,
        );
        assert!(!negative_price.is_valid());
        
        // Valid market order without price
        let valid_market = OrderRequest::market(
            instrument_id,
            OrderSide::Buy,
            1.0,
            10,
        );
        assert!(valid_market.is_valid());
    }

    #[test]
    fn test_order_status() {
        let pending = OrderStatus::Pending;
        let submitted = OrderStatus::Submitted;
        let partially_filled = OrderStatus::PartiallyFilled;
        let filled = OrderStatus::Filled;
        let cancelled = OrderStatus::Cancelled;
        let rejected = OrderStatus::Rejected;
        
        assert!(!pending.is_active());
        assert!(submitted.is_active());
        assert!(partially_filled.is_active());
        assert!(!filled.is_active());
        assert!(!cancelled.is_active());
        assert!(!rejected.is_active());
        
        assert!(!pending.is_complete());
        assert!(!submitted.is_complete());
        assert!(!partially_filled.is_complete());
        assert!(filled.is_complete());
        assert!(cancelled.is_complete());
        assert!(rejected.is_complete());
        
        assert!(!pending.is_filled());
        assert!(!submitted.is_filled());
        assert!(partially_filled.is_filled());
        assert!(filled.is_filled());
        assert!(!cancelled.is_filled());
        assert!(!rejected.is_filled());
    }

    #[test]
    fn test_order_amendment() {
        let client_order_id = uuid::Uuid::new_v4();
        
        let amendment = OrderAmendment::new(client_order_id)
            .with_price(51000.0)
            .with_quantity(2.0);
        
        assert_eq!(amendment.client_order_id, client_order_id);
        assert_eq!(amendment.new_price, Some(51000.0));
        assert_eq!(amendment.new_quantity, Some(2.0));
        assert!(amendment.has_changes());
        
        let empty_amendment = OrderAmendment::new(client_order_id);
        assert!(!empty_amendment.has_changes());
    }

    #[test]
    fn test_order_cancellation() {
        let client_order_id = uuid::Uuid::new_v4();
        
        let cancellation = OrderCancellation::new(client_order_id);
        assert_eq!(cancellation.client_order_id, client_order_id);
        assert_eq!(cancellation.reason, None);
        
        let with_reason = OrderCancellation::with_reason(
            client_order_id,
            "User requested".to_string(),
        );
        assert_eq!(with_reason.reason, Some("User requested".to_string()));
    }
}
