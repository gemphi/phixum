//! Order amendment request.
//!
//! This module contains OrderAmendment which represents
//! a request to modify an existing order.

use serde::{Deserialize, Serialize};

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
