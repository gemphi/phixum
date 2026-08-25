//! Order manager for tracking and managing orders.
//!
//! This module provides the order manager that tracks open orders,
//! fills, and positions, and interfaces with exchange adapters.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{debug, error, warn};

use phixum_model::{FillEvent, InstrumentId, OrderRequest, OrderSide, OrderStatus, OrderType};
use phixum_network::{AdapterError, EventBus, ExchangeAdapter, InfallibleMutex, Position};
use phixum_risk::{CollateralResource, RiskGateway};

/// Open order information.
#[derive(Debug, Clone)]
pub struct OpenOrder {
    /// Client order ID
    pub client_order_id: uuid::Uuid,
    /// Exchange order ID
    pub exchange_order_id: Option<String>,
    /// Instrument ID
    pub instrument_id: InstrumentId,
    /// Order side
    pub side: OrderSide,
    /// Order type
    pub order_type: OrderType,
    /// Quantity
    pub quantity: f64,
    /// Price (for limit orders)
    pub price: Option<f64>,
    /// Filled quantity
    pub filled_quantity: f64,
    /// Average fill price
    pub avg_fill_price: f64,
    /// Order status
    pub status: OrderStatus,
    /// Timestamp in nanoseconds
    pub ts_event: u64,
    /// Collateral allocated to this order
    pub collateral: Option<CollateralResource>,
}

impl OpenOrder {
    /// Create a new open order.
    pub fn new(
        client_order_id: uuid::Uuid,
        instrument_id: InstrumentId,
        side: OrderSide,
        order_type: OrderType,
        quantity: f64,
        price: Option<f64>,
        ts_event: u64,
    ) -> Self {
        Self {
            client_order_id,
            exchange_order_id: None,
            instrument_id,
            side,
            order_type,
            quantity,
            price,
            filled_quantity: 0.0,
            avg_fill_price: 0.0,
            status: OrderStatus::Pending,
            ts_event,
            collateral: None,
        }
    }

    /// Get the remaining quantity.
    pub fn remaining_quantity(&self) -> f64 {
        self.quantity - self.filled_quantity
    }

    /// Check if the order is fully filled.
    pub fn is_filled(&self) -> bool {
        self.filled_quantity >= self.quantity
    }

    /// Check if the order is done (filled, cancelled, or rejected).
    pub fn is_done(&self) -> bool {
        matches!(
            self.status,
            OrderStatus::Filled | OrderStatus::Cancelled | OrderStatus::Rejected
        )
    }

    /// Apply a fill to the order.
    ///
    /// # Arguments
    /// * `fill_quantity` - Quantity filled
    /// * `fill_price` - Fill price
    ///
    /// # Returns
    /// True if order became fully filled
    pub fn apply_fill(&mut self, fill_quantity: f64, fill_price: f64) -> bool {
        let remaining = self.remaining_quantity();
        let actual_fill = fill_quantity.min(remaining);

        self.filled_quantity += actual_fill;

        // Update average fill price
        if self.filled_quantity > 0.0 {
            let total_fill_value = self.avg_fill_price * (self.filled_quantity - actual_fill)
                + fill_price * actual_fill;
            self.avg_fill_price = total_fill_value / self.filled_quantity;
        }

        // Update status
        if self.is_filled() {
            self.status = OrderStatus::Filled;
            true
        } else {
            self.status = OrderStatus::PartiallyFilled;
            false
        }
    }

    /// Cancel the order.
    pub fn cancel(&mut self) {
        self.status = OrderStatus::Cancelled;
    }

    /// Reject the order.
    pub fn reject(&mut self) {
        self.status = OrderStatus::Rejected;
    }
}

/// Order manager for tracking and managing orders.
///
/// This handles order lifecycle management, position tracking,
/// and communication with exchange adapters.
pub struct OrderManager {
    /// Open orders by client order ID
    open_orders: InfallibleMutex<HashMap<uuid::Uuid, OpenOrder>>,
    /// Positions by instrument ID
    positions: InfallibleMutex<HashMap<InstrumentId, Position>>,
    /// Exchange adapter
    adapter: Mutex<Box<dyn ExchangeAdapter>>,
    /// Event bus
    event_bus: Arc<EventBus>,
    /// Risk gateway
    risk_gateway: Arc<RiskGateway>,
}

impl std::fmt::Debug for OrderManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OrderManager")
            .field("open_orders", &self.open_orders)
            .field("positions", &self.positions)
            .field("adapter", &"<ExchangeAdapter>")
            .field("event_bus", &"<EventBus>")
            .field("risk_gateway", &self.risk_gateway)
            .finish()
    }
}

impl OrderManager {
    /// Create a new order manager.
    ///
    /// # Arguments
    /// * `adapter` - Exchange adapter
    /// * `event_bus` - Event bus
    /// * `risk_gateway` - Risk gateway
    ///
    /// # Returns
    /// A new order manager
    pub fn new(
        adapter: Box<dyn ExchangeAdapter>,
        event_bus: Arc<EventBus>,
        risk_gateway: Arc<RiskGateway>,
    ) -> Self {
        Self {
            open_orders: InfallibleMutex::new(HashMap::new()),
            positions: InfallibleMutex::new(HashMap::new()),
            adapter: Mutex::new(adapter),
            event_bus,
            risk_gateway,
        }
    }

    /// Submit a new order.
    ///
    /// # Arguments
    /// * `order` - The order request
    /// * `collateral` - Collateral resource for the order
    ///
    /// # Returns
    /// * `Ok(uuid::Uuid)` - Client order ID if submitted successfully
    /// * `Err(AdapterError)` - If submission fails
    pub async fn submit_order(
        &self,
        order: OrderRequest,
        collateral: CollateralResource,
    ) -> Result<uuid::Uuid, AdapterError> {
        let client_order_id = uuid::Uuid::new_v4();
        let ts_event = chrono::Utc::now().timestamp_nanos_opt().unwrap() as u64;

        debug!(
            "Submitting order: {:?}, client_order_id: {}",
            order, client_order_id
        );

        // Create open order record
        let mut open_order = OpenOrder::new(
            client_order_id,
            order.instrument_id.clone(),
            order.side,
            order.order_type,
            order.quantity,
            order.price,
            ts_event,
        );
        open_order.collateral = Some(collateral);

        // Store the order
        {
            let mut orders = self.open_orders.lock();
            orders.insert(client_order_id, open_order.clone());
        }

        // Submit to exchange
        let exchange_order_id = self.adapter.lock().await.place_order(order.clone()).await?;

        // Update with exchange order ID
        {
            let mut orders = self.open_orders.lock();
            if let Some(stored_order) = orders.get_mut(&client_order_id) {
                stored_order.exchange_order_id = Some(exchange_order_id.clone());
                stored_order.status = OrderStatus::Submitted;
            }
        }

        debug!(
            "Order submitted successfully: client_id={}, exchange_id={}",
            client_order_id, exchange_order_id
        );

        Ok(client_order_id)
    }

    /// Cancel an existing order.
    ///
    /// # Arguments
    /// * `client_order_id` - Client order ID to cancel
    ///
    /// # Returns
    /// * `Ok(())` - If cancellation succeeds
    /// * `Err(AdapterError)` - If cancellation fails
    pub async fn cancel_order(&self, client_order_id: uuid::Uuid) -> Result<(), AdapterError> {
        debug!("Cancelling order: {}", client_order_id);

        // Get the order
        let order = {
            let orders = self.open_orders.lock();
            orders.get(&client_order_id).cloned()
        };

        let order = order.ok_or_else(|| {
            AdapterError::InvalidRequest(format!("Order not found: {}", client_order_id))
        })?;

        if order.is_done() {
            return Err(AdapterError::InvalidRequest(format!(
                "Cannot cancel completed order: {}",
                client_order_id
            )));
        }

        // Cancel on exchange
        if let Some(exchange_order_id) = &order.exchange_order_id {
            self.adapter
                .lock()
                .await
                .cancel_order(exchange_order_id)
                .await?;
        }

        // Update local status
        {
            let mut orders = self.open_orders.lock();
            if let Some(stored_order) = orders.get_mut(&client_order_id) {
                stored_order.cancel();
            }
        }

        // Release collateral
        if let Some(collateral) = order.collateral {
            let order_request = OrderRequest {
                instrument_id: order.instrument_id.clone(),
                side: order.side,
                order_type: order.order_type,
                quantity: order.quantity,
                price: order.price,
                priority: 0,
            };
            self.risk_gateway
                .release_collateral(&order_request, collateral, false);
        }

        debug!("Order cancelled successfully: {}", client_order_id);
        Ok(())
    }

    /// Amend an existing order.
    ///
    /// # Arguments
    /// * `client_order_id` - Client order ID to amend
    /// * `new_price` - New price (if changed)
    /// * `new_qty` - New quantity (if changed)
    ///
    /// # Returns
    /// * `Ok(())` - If amendment succeeds
    /// * `Err(AdapterError)` - If amendment fails
    pub async fn amend_order(
        &self,
        client_order_id: uuid::Uuid,
        new_price: f64,
        new_qty: f64,
    ) -> Result<(), AdapterError> {
        debug!(
            "Amending order: {} to price={}, qty={}",
            client_order_id, new_price, new_qty
        );

        // Get the order
        let order = {
            let orders = self.open_orders.lock();
            orders.get(&client_order_id).cloned()
        };

        let order = order.ok_or_else(|| {
            AdapterError::InvalidRequest(format!("Order not found: {}", client_order_id))
        })?;

        if order.is_done() {
            return Err(AdapterError::InvalidRequest(format!(
                "Cannot amend completed order: {}",
                client_order_id
            )));
        }

        if let Some(exchange_order_id) = &order.exchange_order_id {
            // Amend on exchange
            self.adapter
                .lock()
                .await
                .amend_order(exchange_order_id, new_price, new_qty)
                .await?;
        }

        // Update local order
        {
            let mut orders = self.open_orders.lock();
            if let Some(stored_order) = orders.get_mut(&client_order_id) {
                stored_order.price = Some(new_price);
                stored_order.quantity = new_qty;
                stored_order.status = OrderStatus::Submitted;
            }
        }

        debug!("Order amended successfully: {}", client_order_id);
        Ok(())
    }

    /// Handle a fill notification from the exchange.
    ///
    /// # Arguments
    /// * `fill` - The fill event
    pub fn handle_fill(&self, fill: FillEvent) {
        debug!("Handling fill: {:?}", fill);

        // Update the order
        let order = {
            let mut orders = self.open_orders.lock();
            if let Some(order) = orders.get_mut(&fill.client_order_id) {
                let was_filled = order.apply_fill(fill.quantity, fill.price);

                if was_filled {
                    // Release collateral for filled order
                    if let Some(collateral) = order.collateral.take() {
                        let order_request = OrderRequest {
                            instrument_id: order.instrument_id.clone(),
                            side: order.side,
                            order_type: order.order_type,
                            quantity: order.quantity,
                            price: order.price,
                            priority: 0, // Not used for fills
                        };
                        self.risk_gateway
                            .release_collateral(&order_request, collateral, true);
                    }
                }

                order.clone()
            } else {
                warn!("Received fill for unknown order: {}", fill.client_order_id);
                return;
            }
        };

        // Update position
        self.update_position(&fill.instrument_id, fill.side, fill.quantity, fill.price);

        // Publish fill event
        let _ = self.event_bus.publish_fill(fill);
    }

    /// Get open orders.
    ///
    /// # Returns
    /// Vector of open orders
    pub fn get_open_orders(&self) -> Vec<OpenOrder> {
        let orders = self.open_orders.lock();
        orders.values().cloned().collect()
    }

    /// Get open orders for an instrument.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    ///
    /// # Returns
    /// Vector of open orders for the instrument
    pub fn get_open_orders_for_instrument(&self, instrument_id: &InstrumentId) -> Vec<OpenOrder> {
        let orders = self.open_orders.lock();
        orders
            .values()
            .filter(|order| order.instrument_id == *instrument_id)
            .cloned()
            .collect()
    }

    /// Get current positions.
    ///
    /// # Returns
    /// HashMap of positions by instrument ID
    pub fn get_positions(&self) -> HashMap<InstrumentId, Position> {
        let positions = self.positions.lock();
        positions.clone()
    }

    /// Get position for an instrument.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    ///
    /// # Returns
    /// Current position, if any
    pub fn get_position(&self, instrument_id: &InstrumentId) -> Option<Position> {
        let positions = self.positions.lock();
        positions.get(instrument_id).cloned()
    }

    /// Update position based on fill.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    /// * `side` - The side of the fill
    /// * `quantity` - The fill quantity
    /// * `price` - The fill price
    fn update_position(
        &self,
        instrument_id: &InstrumentId,
        side: OrderSide,
        quantity: f64,
        price: f64,
    ) {
        let mut positions = self.positions.lock();
        let position = positions
            .entry(instrument_id.clone())
            .or_insert_with(|| Position {
                instrument_id: instrument_id.clone(),
                size: 0.0,
                entry_price: price,
                market_value: 0.0,
                unrealized_pnl: 0.0,
                side,
            });

        // Update position size and entry price
        let signed_qty = match side {
            OrderSide::Buy => quantity,
            OrderSide::Sell => -quantity,
        };

        if position.size == 0.0 {
            // New position
            position.size = signed_qty;
            position.entry_price = price;
        } else if (position.size > 0.0 && signed_qty > 0.0)
            || (position.size < 0.0 && signed_qty < 0.0)
        {
            // Adding to existing position
            let total_qty = position.size.abs() + quantity;
            position.entry_price =
                (position.entry_price * position.size.abs() + price * quantity) / total_qty;
            position.size += signed_qty;
        } else {
            // Reducing or flipping position
            if signed_qty.abs() >= position.size.abs() {
                // Flipping position
                let remaining = signed_qty.abs() - position.size.abs();
                position.entry_price = price;
                position.size = if signed_qty > 0.0 {
                    remaining
                } else {
                    -remaining
                };
            } else {
                // Reducing position
                position.size += signed_qty;
            }
        }

        position.market_value = position.size * price;
    }

    /// Clean up completed orders.
    ///
    /// Removes orders that are done (filled, cancelled, rejected) from memory.
    pub fn cleanup_completed_orders(&self) {
        let mut orders = self.open_orders.lock();
        orders.retain(|_, order| !order.is_done());
    }

    /// Get order statistics.
    ///
    /// # Returns
    /// Order statistics
    pub fn get_order_stats(&self) -> OrderStats {
        let orders = self.open_orders.lock();
        let mut stats = OrderStats::default();

        for order in orders.values() {
            stats.total_orders += 1;
            match order.status {
                OrderStatus::Pending => stats.new_orders += 1,
                OrderStatus::Submitted => stats.submitted_orders += 1,
                OrderStatus::PartiallyFilled => stats.partially_filled_orders += 1,
                OrderStatus::Filled => stats.filled_orders += 1,
                OrderStatus::Cancelled => stats.cancelled_orders += 1,
                OrderStatus::Rejected => stats.rejected_orders += 1,
            }
        }

        stats
    }
}

/// Order statistics.
#[derive(Debug, Clone, Default)]
pub struct OrderStats {
    /// Total number of orders
    pub total_orders: usize,
    /// Number of new orders
    pub new_orders: usize,
    /// Number of submitted orders
    pub submitted_orders: usize,
    /// Number of partially filled orders
    pub partially_filled_orders: usize,
    /// Number of filled orders
    pub filled_orders: usize,
    /// Number of cancelled orders
    pub cancelled_orders: usize,
    /// Number of rejected orders
    pub rejected_orders: usize,
    /// Number of amended orders
    pub amended_orders: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use phixum_model::OrderSide;

    #[test]
    fn test_open_order_creation() {
        let order = OpenOrder::new(
            uuid::Uuid::new_v4(),
            "BTC-25DEC24-50000-C".into(),
            OrderSide::Buy,
            OrderType::Limit,
            10.0,
            Some(1000.0),
            1234567890,
        );

        assert_eq!(order.remaining_quantity(), 10.0);
        assert!(!order.is_filled());
        assert!(!order.is_done());
    }

    #[test]
    fn test_order_fill() {
        let mut order = OpenOrder::new(
            uuid::Uuid::new_v4(),
            "BTC-25DEC24-50000-C".into(),
            OrderSide::Buy,
            OrderType::Limit,
            10.0,
            Some(1000.0),
            1234567890,
        );

        // Partial fill
        let fully_filled = order.apply_fill(3.0, 1000.0);
        assert!(!fully_filled);
        assert_eq!(order.filled_quantity, 3.0);
        assert_eq!(order.remaining_quantity(), 7.0);
        assert_eq!(order.status, OrderStatus::PartiallyFilled);

        // Complete fill
        let fully_filled = order.apply_fill(7.0, 1005.0);
        assert!(fully_filled);
        assert_eq!(order.filled_quantity, 10.0);
        assert_eq!(order.remaining_quantity(), 0.0);
        assert_eq!(order.status, OrderStatus::Filled);
        assert!(order.is_filled());
        assert!(order.is_done());
    }

    #[test]
    fn test_order_cancellation() {
        let mut order = OpenOrder::new(
            uuid::Uuid::new_v4(),
            "BTC-25DEC24-50000-C".into(),
            OrderSide::Buy,
            OrderType::Limit,
            10.0,
            Some(1000.0),
            1234567890,
        );

        order.cancel();
        assert_eq!(order.status, OrderStatus::Cancelled);
        assert!(order.is_done());
    }

    #[test]
    fn test_average_fill_price() {
        let mut order = OpenOrder::new(
            uuid::Uuid::new_v4(),
            "BTC-25DEC24-50000-C".into(),
            OrderSide::Buy,
            OrderType::Limit,
            10.0,
            Some(1000.0),
            1234567890,
        );

        order.apply_fill(3.0, 1000.0);
        assert_eq!(order.avg_fill_price, 1000.0);

        order.apply_fill(7.0, 1005.0);
        assert_eq!(order.avg_fill_price, 1003.5); // (3*1000 + 7*1005) / 10
    }
}
