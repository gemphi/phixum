//! Order cancellation request.

use serde::{Deserialize, Serialize};

/// Order cancellation request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderCancellation {
    /// Client order ID to cancel.
    pub client_order_id: uuid::Uuid,
}

impl OrderCancellation {
    /// Create a new order cancellation request.
    pub fn new(client_order_id: uuid::Uuid) -> Self {
        Self { client_order_id }
    }
}
