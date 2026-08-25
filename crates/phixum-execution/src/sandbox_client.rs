//! Sandbox execution client for paper trading.
//!
//! This module provides a sandbox execution client that implements
//! the ExchangeAdapter trait using the in-memory matching engine.

use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::{debug, info};

use super::matching_engine::PriceLevelSnapshot;
use super::{InMemoryMatchingEngine, LatencyModel, StaticLatencyModel};
use phixum_model::{CryptoOption, InstrumentId, OrderRequest};
use phixum_network::{
    AccountSummary, AdapterError, EventBus, ExchangeAdapter, OpenOrder, Position, TickEvent,
};

/// Sandbox execution client for paper trading.
///
/// This implements the ExchangeAdapter trait using an in-memory
/// matching engine, enabling live paper trading and backtesting
/// with no changes to the core trading engine.
pub struct SandboxExecutionClient {
    /// In-memory matching engines per instrument
    engines: HashMap<InstrumentId, InMemoryMatchingEngine>,
    /// Event bus for publishing events
    event_bus: Arc<EventBus>,
    /// Current account state
    account: AccountSummary,
    /// Current positions
    positions: HashMap<InstrumentId, Position>,
    /// Open orders
    open_orders: HashMap<String, OpenOrder>,
    /// Available instruments
    instruments: HashMap<String, Vec<CryptoOption>>,
    /// Connection state
    connected: bool,
}

impl std::fmt::Debug for SandboxExecutionClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SandboxExecutionClient")
            .field("engines", &self.engines)
            .field("event_bus", &"<EventBus>")
            .field("account", &self.account)
            .field("positions", &self.positions)
            .field("open_orders", &self.open_orders)
            .field("instruments", &self.instruments)
            .field("connected", &self.connected)
            .finish()
    }
}

impl SandboxExecutionClient {
    /// Create a new sandbox execution client.
    ///
    /// # Arguments
    /// * `event_bus` - Event bus for publishing events
    /// * `initial_balance` - Initial account balance in USD
    ///
    /// # Returns
    /// A new sandbox execution client
    pub fn new(event_bus: Arc<EventBus>, initial_balance: f64) -> Self {
        Self {
            engines: HashMap::new(),
            event_bus,
            account: AccountSummary {
                available_collateral_usd: initial_balance,
                total_balance_usd: initial_balance,
                margin_used_usd: 0.0,
                currency: "USD".to_string(),
            },
            positions: HashMap::new(),
            open_orders: HashMap::new(),
            instruments: HashMap::new(),
            connected: false,
        }
    }

    /// Add an instrument to the sandbox.
    ///
    /// # Arguments
    /// * `instrument` - The instrument to add
    pub fn add_instrument(&mut self, instrument: CryptoOption) {
        let underlying = instrument.underlying.clone();
        self.instruments
            .entry(underlying)
            .or_default()
            .push(instrument);
    }

    /// Get the matching engine for an instrument.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    ///
    /// # Returns
    /// The matching engine for the instrument
    fn get_engine(&mut self, instrument_id: &InstrumentId) -> &mut InMemoryMatchingEngine {
        let latency_model =
            Some(Box::new(StaticLatencyModel::realistic()) as Box<dyn LatencyModel>);
        let (_tx, _rx) = tokio::sync::mpsc::unbounded_channel();

        self.engines
            .entry(instrument_id.clone())
            .or_insert_with(|| InMemoryMatchingEngine::new(latency_model, _tx))
    }

    /// Simulate market data update.
    ///
    /// # Arguments
    /// * `tick` - Market data tick
    pub fn simulate_market_data(&mut self, tick: TickEvent) {
        debug!("Simulating market data: {:?}", tick);

        // Process the tick in the appropriate engine
        if let Some(_engine) = self.engines.get_mut(&tick.instrument_id) {
            // This would normally come from the event bus
            // For simulation, we're calling it directly
        }

        // Publish to event bus
        let _ = self.event_bus.publish_tick(tick);
    }

    /// Get the order book snapshot for an instrument.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    /// * `depth` - Number of price levels
    ///
    /// # Returns
    /// Order book snapshot
    pub fn get_order_book(
        &self,
        instrument_id: &InstrumentId,
        depth: usize,
    ) -> Option<PriceLevelSnapshot> {
        self.engines
            .get(instrument_id)
            .map(|engine| engine.get_book_snapshot(instrument_id, depth))
    }

    /// Advance simulation time.
    ///
    /// # Arguments
    /// * `ts_now` - Current timestamp
    pub fn advance_time(&mut self, ts_now: u64) {
        for engine in self.engines.values_mut() {
            engine.advance_clock(ts_now);
        }
    }
}

#[async_trait]
impl ExchangeAdapter for SandboxExecutionClient {
    async fn connect(&mut self) -> Result<(), AdapterError> {
        info!("Connecting sandbox execution client");
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), AdapterError> {
        info!("Disconnecting sandbox execution client");
        self.connected = false;
        Ok(())
    }

    async fn subscribe_ticker(&mut self, instrument_id: &InstrumentId) -> Result<(), AdapterError> {
        debug!("Subscribing to ticker for: {}", instrument_id);
        // In sandbox, we don't actually subscribe to external data
        // Market data is simulated via simulate_market_data()
        Ok(())
    }

    async fn subscribe_order_book(
        &mut self,
        instrument_id: &InstrumentId,
    ) -> Result<(), AdapterError> {
        debug!("Subscribing to order book for: {}", instrument_id);
        // In sandbox, order book data is generated internally
        Ok(())
    }

    async fn place_order(&mut self, order: OrderRequest) -> Result<String, AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        debug!("Placing order: {:?}", order);

        // Generate exchange order ID
        let exchange_order_id = format!("SANDBOX-{}", uuid::Uuid::new_v4());

        // Get or create engine for this instrument
        let engine = self.get_engine(&order.instrument_id);

        // Convert to trading command
        let command = super::TradingCommand::InsertOrder {
            client_order_id: uuid::Uuid::new_v4(), // This would come from OrderManager
            instrument_id: order.instrument_id.clone(),
            side: order.side,
            order_type: order.order_type,
            price: order.price,
            quantity: order.quantity,
            ts_event: chrono::Utc::now().timestamp_nanos_opt().unwrap() as u64,
        };

        // Send command to engine
        engine.send_command(
            command,
            chrono::Utc::now().timestamp_nanos_opt().unwrap() as u64,
        );

        // Store order in open orders
        let open_order = OpenOrder {
            client_order_id: uuid::Uuid::new_v4(), // This would come from OrderManager
            exchange_order_id: exchange_order_id.clone(),
            instrument_id: order.instrument_id,
            side: order.side,
            order_type: order.order_type,
            quantity: order.quantity,
            price: order.price,
            filled_quantity: 0.0,
            status: "SUBMITTED".to_string(),
            ts_event: chrono::Utc::now().timestamp_nanos_opt().unwrap() as u64,
        };

        self.open_orders
            .insert(exchange_order_id.clone(), open_order);

        Ok(exchange_order_id)
    }

    async fn cancel_order(&mut self, client_order_id: &str) -> Result<(), AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        debug!("Cancelling order: {}", client_order_id);

        // Find the order
        if let Some(order) = self.open_orders.get(client_order_id) {
            // Get engine and send cancel command
            if let Some(engine) = self.engines.get_mut(&order.instrument_id) {
                let command = super::TradingCommand::CancelOrder {
                    client_order_id: uuid::Uuid::new_v4(), // This would be the actual client order ID
                    ts_event: chrono::Utc::now().timestamp_nanos_opt().unwrap() as u64,
                };

                engine.send_command(
                    command,
                    chrono::Utc::now().timestamp_nanos_opt().unwrap() as u64,
                );
            }

            // Update order status
            if let Some(stored_order) = self.open_orders.get_mut(client_order_id) {
                stored_order.status = "CANCELLED".to_string();
            }

            Ok(())
        } else {
            Err(AdapterError::InvalidRequest(format!(
                "Order not found: {}",
                client_order_id
            )))
        }
    }

    async fn amend_order(
        &mut self,
        client_order_id: &str,
        new_price: f64,
        new_qty: f64,
    ) -> Result<(), AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        debug!(
            "Amending order: {} to price={}, qty={}",
            client_order_id, new_price, new_qty
        );

        // Find the order
        if let Some(order) = self.open_orders.get(client_order_id) {
            // Get engine and send amend command
            if let Some(engine) = self.engines.get_mut(&order.instrument_id) {
                let command = super::TradingCommand::UpdateOrder {
                    client_order_id: uuid::Uuid::new_v4(), // This would be the actual client order ID
                    new_price: Some(new_price),
                    new_quantity: Some(new_qty),
                    ts_event: chrono::Utc::now().timestamp_nanos_opt().unwrap() as u64,
                };

                engine.send_command(
                    command,
                    chrono::Utc::now().timestamp_nanos_opt().unwrap() as u64,
                );
            }

            // Update order
            if let Some(stored_order) = self.open_orders.get_mut(client_order_id) {
                stored_order.price = Some(new_price);
                stored_order.quantity = new_qty;
                stored_order.status = "AMENDED".to_string();
            }

            Ok(())
        } else {
            Err(AdapterError::InvalidRequest(format!(
                "Order not found: {}",
                client_order_id
            )))
        }
    }

    async fn get_instruments(&self, underlying: &str) -> Result<Vec<CryptoOption>, AdapterError> {
        debug!("Getting instruments for underlying: {}", underlying);

        Ok(self
            .instruments
            .get(underlying)
            .cloned()
            .unwrap_or_default())
    }

    async fn get_account_summary(&self) -> Result<AccountSummary, AdapterError> {
        debug!("Getting account summary");
        Ok(self.account.clone())
    }

    async fn get_positions(&self) -> Result<Vec<Position>, AdapterError> {
        debug!("Getting positions");
        Ok(self.positions.values().cloned().collect())
    }

    async fn get_open_orders(&self) -> Result<Vec<OpenOrder>, AdapterError> {
        debug!("Getting open orders");
        Ok(self.open_orders.values().cloned().collect())
    }

    async fn cancel_all_orders(&mut self) -> Result<(), AdapterError> {
        debug!("Cancelling all orders");
        // In sandbox, this would send cancel commands to all engines
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }

    fn exchange_name(&self) -> &'static str {
        "SANDBOX"
    }
}

impl Default for SandboxExecutionClient {
    fn default() -> Self {
        let (_tx, _rx) = tokio::sync::broadcast::channel::<i32>(1000);
        let event_bus = Arc::new(EventBus::new());
        Self::new(event_bus, 100000.0) // $100k default balance
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phixum_model::{OrderSide, OrderType};

    #[test]
    fn test_sandbox_creation() {
        let (_tx, _rx) = tokio::sync::broadcast::channel::<i32>(1000);
        let event_bus = Arc::new(EventBus::new());
        let sandbox = SandboxExecutionClient::new(event_bus, 50000.0);

        assert!(!sandbox.connected);
        assert_eq!(sandbox.account.total_balance_usd, 50000.0);
        assert!(sandbox.engines.is_empty());
    }

    #[test]
    fn test_add_instrument() {
        let (_tx, _rx) = tokio::sync::broadcast::channel::<i32>(1000);
        let event_bus = Arc::new(EventBus::new());
        let mut sandbox = SandboxExecutionClient::new(event_bus, 50000.0);

        let instrument = CryptoOption {
            id: "BTC-25DEC24-50000-C".into(),
            underlying: "BTC".to_string(),
            option_kind: phixum_model::OptionKind::Call,
            strike_price: 50000.0,
            expiration_ns: 1835328000000000000, // 2028-03-25
            price_precision: 2,
        };

        sandbox.add_instrument(instrument.clone());
        assert_eq!(sandbox.instruments.get("BTC").unwrap().len(), 1);
    }

    #[tokio::test]
    async fn test_connect_disconnect() {
        let (_tx, _rx) = tokio::sync::broadcast::channel::<i32>(1000);
        let event_bus = Arc::new(EventBus::new());
        let mut sandbox = SandboxExecutionClient::new(event_bus, 50000.0);

        assert!(!sandbox.connected);

        sandbox.connect().await.unwrap();
        assert!(sandbox.connected);

        sandbox.disconnect().await.unwrap();
        assert!(!sandbox.connected);
    }

    #[tokio::test]
    async fn test_place_order() {
        let (_tx, _rx) = tokio::sync::broadcast::channel::<i32>(1000);
        let event_bus = Arc::new(EventBus::new());
        let mut sandbox = SandboxExecutionClient::new(event_bus, 50000.0);

        sandbox.connect().await.unwrap();

        let order = OrderRequest {
            instrument_id: "BTC-25DEC24-50000-C".into(),
            side: OrderSide::Buy,
            order_type: OrderType::Limit,
            quantity: 1.0,
            price: Some(1000.0),
            priority: 10,
        };

        let result = sandbox.place_order(order).await;
        assert!(result.is_ok());

        let exchange_order_id = result.unwrap();
        assert!(exchange_order_id.starts_with("SANDBOX-"));
        assert_eq!(sandbox.open_orders.len(), 1);
    }

    #[tokio::test]
    async fn test_place_order_not_connected() {
        let (_tx, _rx) = tokio::sync::broadcast::channel::<i32>(1000);
        let event_bus = Arc::new(EventBus::new());
        let mut sandbox = SandboxExecutionClient::new(event_bus, 50000.0);

        let order = OrderRequest {
            instrument_id: "BTC-25DEC24-50000-C".into(),
            side: OrderSide::Buy,
            order_type: OrderType::Limit,
            quantity: 1.0,
            price: Some(1000.0),
            priority: 10,
        };

        let result = sandbox.place_order(order).await;
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            AdapterError::ConnectionError(_)
        ));
    }
}
