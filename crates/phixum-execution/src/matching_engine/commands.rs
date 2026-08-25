//! Trading commands for the matching engine.
//!
//! This module defines the various commands that can be processed
//! by the matching engine.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use phixum_model::{
    InstrumentId, OrderAmendment, OrderCancellation, OrderSide, OrderStatus, OrderType,
};

/// Trading commands that can be sent to the matching engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TradingCommand {
    /// Insert a new order
    InsertOrder {
        /// Client order ID
        client_order_id: Uuid,
        /// Instrument ID
        instrument_id: InstrumentId,
        /// Order side
        side: OrderSide,
        /// Order type
        order_type: OrderType,
        /// Price (for limit orders)
        price: Option<f64>,
        /// Quantity
        quantity: f64,
        /// Timestamp in nanoseconds
        ts_event: u64,
    },

    /// Update an existing order
    UpdateOrder {
        /// Client order ID
        client_order_id: Uuid,
        /// New price (if changed)
        new_price: Option<f64>,
        /// New quantity (if changed)
        new_quantity: Option<f64>,
        /// Timestamp in nanoseconds
        ts_event: u64,
    },

    /// Cancel an order
    CancelOrder {
        /// Client order ID
        client_order_id: Uuid,
        /// Timestamp in nanoseconds
        ts_event: u64,
    },

    /// Cancel all orders for an instrument
    CancelAllOrders {
        /// Instrument ID
        instrument_id: InstrumentId,
        /// Timestamp in nanoseconds
        ts_event: u64,
    },

    /// Mass cancel orders
    MassCancelOrders {
        /// Order IDs to cancel
        order_ids: Vec<Uuid>,
        /// Timestamp in nanoseconds
        ts_event: u64,
    },
}

impl TradingCommand {
    /// Get the timestamp of the command.
    pub fn ts_event(&self) -> u64 {
        match self {
            TradingCommand::InsertOrder { ts_event, .. } => *ts_event,
            TradingCommand::UpdateOrder { ts_event, .. } => *ts_event,
            TradingCommand::CancelOrder { ts_event, .. } => *ts_event,
            TradingCommand::CancelAllOrders { ts_event, .. } => *ts_event,
            TradingCommand::MassCancelOrders { ts_event, .. } => *ts_event,
        }
    }

    /// Get the client order ID if applicable.
    pub fn client_order_id(&self) -> Option<Uuid> {
        match self {
            TradingCommand::InsertOrder {
                client_order_id, ..
            } => Some(*client_order_id),
            TradingCommand::UpdateOrder {
                client_order_id, ..
            } => Some(*client_order_id),
            TradingCommand::CancelOrder {
                client_order_id, ..
            } => Some(*client_order_id),
            TradingCommand::CancelAllOrders { .. } => None,
            TradingCommand::MassCancelOrders { .. } => None,
        }
    }

    /// Get the instrument ID if applicable.
    pub fn instrument_id(&self) -> Option<&InstrumentId> {
        match self {
            TradingCommand::InsertOrder { instrument_id, .. } => Some(instrument_id),
            TradingCommand::UpdateOrder { .. } => None,
            TradingCommand::CancelOrder { .. } => None,
            TradingCommand::CancelAllOrders { instrument_id, .. } => Some(instrument_id),
            TradingCommand::MassCancelOrders { .. } => None,
        }
    }
}
