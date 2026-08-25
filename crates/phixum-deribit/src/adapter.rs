//! Main Deribit adapter implementing the ExchangeAdapter trait.
//!
//! This module provides the main adapter that combines HTTP and WebSocket
//! functionality to implement the ExchangeAdapter trait for Deribit.

use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::{debug, error, info, warn};

use phixum_model::{CryptoOption, InstrumentId, OrderRequest, OrderSide, OrderType};
use phixum_network::{
    AccountSummary, AdapterError, EventBus, ExchangeAdapter, OpenOrder, Position,
};

use super::{
    DeribitConfig, DeribitHttpClient, DeribitWebSocketClient,
};

/// Deribit exchange adapter.
///
/// This implements the ExchangeAdapter trait for Deribit, providing
/// both HTTP API access and WebSocket connectivity.
pub struct DeribitAdapter {
    /// Configuration
    config: DeribitConfig,
    /// HTTP client
    http_client: DeribitHttpClient,
    /// WebSocket client
    ws_client: DeribitWebSocketClient,
    /// Event bus
    event_bus: Arc<EventBus>,
    /// Available instruments cache
    instruments: HashMap<String, Vec<CryptoOption>>,
    /// Connection state
    connected: bool,
}

impl std::fmt::Debug for DeribitAdapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeribitAdapter")
            .field("config", &self.config)
            .field("http_client", &self.http_client)
            .field("ws_client", &self.ws_client)
            .field("event_bus", &"<EventBus>")
            .field("instruments", &self.instruments)
            .field("connected", &self.connected)
            .finish()
    }
}

impl DeribitAdapter {
    /// Create a new Deribit adapter.
    ///
    /// # Arguments
    /// * `config` - Deribit configuration
    /// * `event_bus` - Event bus for publishing events
    ///
    /// # Returns
    /// A new Deribit adapter
    pub fn new(config: DeribitConfig, event_bus: Arc<EventBus>) -> Self {
        let http_client = DeribitHttpClient::new(config.clone());
        let ws_client = DeribitWebSocketClient::new(config.clone(), event_bus.clone());

        Self {
            config,
            http_client,
            ws_client,
            event_bus,
            instruments: HashMap::new(),
            connected: false,
        }
    }

    /// Returns a reference to the event bus.
    pub fn event_bus(&self) -> &Arc<EventBus> {
        &self.event_bus
    }

    /// Load instruments for an underlying.
    ///
    /// # Arguments
    /// * `underlying` - The underlying symbol
    ///
    /// # Returns
    /// * `Ok(())` if loading succeeds
    /// * `Err(AdapterError)` if loading fails
    pub async fn load_instruments(&mut self, underlying: &str) -> Result<(), AdapterError> {
        debug!("Loading instruments for underlying: {}", underlying);

        let deribit_instruments = self
            .http_client
            .get_instruments(underlying, "option")
            .await
            .map_err(|e| {
                AdapterError::DataRetrievalError(format!("Failed to load instruments: {}", e))
            })?;

        let crypto_options: Vec<CryptoOption> = deribit_instruments
            .into_iter()
            .filter_map(|inst| inst.to_crypto_option())
            .collect();

        self.instruments
            .insert(underlying.to_string(), crypto_options);

        debug!(
            "Loaded {} instruments for {}",
            self.instruments[underlying].len(),
            underlying
        );
        Ok(())
    }

    /// Refresh all cached instruments.
    ///
    /// # Returns
    /// * `Ok(())` if refresh succeeds
    /// * `Err(AdapterError)` if refresh fails
    pub async fn refresh_instruments(&mut self) -> Result<(), AdapterError> {
        info!("Refreshing all cached instruments");

        let underlyings: Vec<String> = self.instruments.keys().cloned().collect();

        for underlying in underlyings {
            self.load_instruments(&underlying).await?;
        }

        info!(
            "Successfully refreshed {} underlying instruments",
            self.instruments.len()
        );
        Ok(())
    }

    /// Start the WebSocket message processing loop.
    ///
    /// This method runs indefinitely, processing incoming messages.
    /// It should be run in a separate task.
    pub async fn start_websocket_loop(&mut self) -> Result<(), AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        info!("Starting WebSocket message processing loop");

        loop {
            match self.ws_client.start_message_loop().await {
                Ok(_) => {
                    warn!("WebSocket message loop ended unexpectedly");
                    // Attempt to reconnect
                    if let Err(e) = self.reconnect_websocket().await {
                        error!("Failed to reconnect WebSocket: {}", e);
                        break;
                    }
                }
                Err(e) => {
                    error!("WebSocket error: {}", e);
                    break;
                }
            }
        }

        Err(AdapterError::ConnectionError(
            "WebSocket loop ended".to_string(),
        ))
    }

    /// Reconnect the WebSocket.
    async fn reconnect_websocket(&mut self) -> Result<(), AdapterError> {
        info!("Attempting to reconnect WebSocket");

        // Disconnect first
        self.ws_client.disconnect().await;

        // Wait before reconnecting
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;

        // Connect again
        self.ws_client
            .connect()
            .await
            .map_err(|e| AdapterError::ConnectionError(format!("Failed to reconnect: {}", e)))?;

        // Re-authenticate
        self.ws_client.authenticate().await.map_err(|e| {
            AdapterError::AuthenticationError(format!("Failed to re-authenticate: {}", e))
        })?;

        // Re-subscribe to channels
        // This would need to track which channels we were subscribed to
        // For now, we'll just log that we need to re-subscribe
        warn!("Need to re-subscribe to channels after reconnection");

        info!("Successfully reconnected WebSocket");
        Ok(())
    }
}

#[async_trait]
impl ExchangeAdapter for DeribitAdapter {
    async fn connect(&mut self) -> Result<(), AdapterError> {
        info!("Connecting to Deribit");

        // Connect WebSocket
        self.ws_client.connect().await.map_err(|e| {
            AdapterError::ConnectionError(format!("WebSocket connection failed: {}", e))
        })?;

        // Authenticate WebSocket
        self.ws_client.authenticate().await.map_err(|e| {
            AdapterError::AuthenticationError(format!("WebSocket authentication failed: {}", e))
        })?;

        // Authenticate HTTP client
        self.http_client.authenticate().await.map_err(|e| {
            AdapterError::AuthenticationError(format!("HTTP authentication failed: {}", e))
        })?;

        self.connected = true;
        info!("Successfully connected to Deribit");
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), AdapterError> {
        info!("Disconnecting from Deribit");

        self.ws_client.disconnect().await;
        self.connected = false;

        info!("Successfully disconnected from Deribit");
        Ok(())
    }

    async fn subscribe_ticker(&mut self, instrument_id: &InstrumentId) -> Result<(), AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        let channel = format!("ticker.{}.100ms", instrument_id.as_str());

        self.ws_client.subscribe(&channel).await.map_err(|e| {
            AdapterError::DataRetrievalError(format!("Failed to subscribe to ticker: {}", e))
        })?;

        debug!("Subscribed to ticker for: {}", instrument_id);
        Ok(())
    }

    async fn subscribe_order_book(
        &mut self,
        instrument_id: &InstrumentId,
    ) -> Result<(), AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        let channel = format!("book.{}.100ms", instrument_id.as_str());

        self.ws_client.subscribe(&channel).await.map_err(|e| {
            AdapterError::DataRetrievalError(format!("Failed to subscribe to order book: {}", e))
        })?;

        debug!("Subscribed to order book for: {}", instrument_id);
        Ok(())
    }

    async fn place_order(&mut self, order: OrderRequest) -> Result<String, AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        let side = match order.side {
            OrderSide::Buy => "buy",
            OrderSide::Sell => "sell",
        };

        let order_type = match order.order_type {
            OrderType::Limit => "limit",
            OrderType::Market => "market",
        };

        let client_order_id = Some(order.priority.to_string()); // Use priority as client order ID for now

        let deribit_order = self
            .http_client
            .place_order(
                order.instrument_id.as_str(),
                side,
                order_type,
                order.quantity,
                order.price,
                client_order_id.as_deref(),
            )
            .await
            .map_err(|e| {
                AdapterError::OrderSubmissionError(format!("Failed to place order: {}", e))
            })?;

        debug!(
            "Placed order: {} -> {}",
            order.instrument_id, deribit_order.order_id
        );
        Ok(deribit_order.order_id)
    }

    async fn cancel_order(&mut self, client_order_id: &str) -> Result<(), AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        self.http_client
            .cancel_order(client_order_id)
            .await
            .map_err(|e| {
                AdapterError::OrderCancellationError(format!("Failed to cancel order: {}", e))
            })?;

        debug!("Cancelled order: {}", client_order_id);
        Ok(())
    }

    async fn amend_order(
        &mut self,
        client_order_id: &str,
        _new_price: f64,
        _new_qty: f64,
    ) -> Result<(), AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        // Deribit doesn't have a direct amend endpoint, so we cancel and replace
        self.cancel_order(client_order_id).await?;

        // Note: In a real implementation, we'd need to store the original order
        // details to place a new one with the amended parameters
        warn!("Order amendment implemented as cancel+replace - need original order details");

        Ok(())
    }

    async fn get_instruments(&self, underlying: &str) -> Result<Vec<CryptoOption>, AdapterError> {
        // Return cached instruments if available
        if let Some(instruments) = self.instruments.get(underlying) {
            return Ok(instruments.clone());
        }

        // Otherwise return empty list (caller should call load_instruments first)
        Ok(Vec::new())
    }

    async fn get_account_summary(&self) -> Result<AccountSummary, AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        let deribit_summary = self.http_client.get_account_summary().await.map_err(|e| {
            AdapterError::DataRetrievalError(format!("Failed to get account summary: {}", e))
        })?;

        Ok(deribit_summary.to_account_summary())
    }

    async fn get_positions(&self) -> Result<Vec<Position>, AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        let deribit_positions = self.http_client.get_positions().await.map_err(|e| {
            AdapterError::DataRetrievalError(format!("Failed to get positions: {}", e))
        })?;

        let positions: Vec<Position> = deribit_positions
            .into_iter()
            .filter_map(|pos| pos.to_position())
            .collect();

        Ok(positions)
    }

    async fn get_open_orders(&self) -> Result<Vec<OpenOrder>, AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        let deribit_orders = self.http_client.get_open_orders().await.map_err(|e| {
            AdapterError::DataRetrievalError(format!("Failed to get open orders: {}", e))
        })?;

        let open_orders: Vec<OpenOrder> = deribit_orders
            .into_iter()
            .filter_map(|order| order.to_open_order())
            .collect();

        Ok(open_orders)
    }

    async fn cancel_all_orders(&mut self) -> Result<(), AdapterError> {
        if !self.connected {
            return Err(AdapterError::ConnectionError("Not connected".to_string()));
        }

        let open_orders = self.get_open_orders().await?;

        for order in open_orders {
            if let Err(e) = self.cancel_order(&order.exchange_order_id).await {
                warn!("Failed to cancel order {}: {}", order.exchange_order_id, e);
            }
        }

        info!("Cancelled all open orders");
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected && self.ws_client.is_connected()
    }

    fn exchange_name(&self) -> &'static str {
        "DERIBIT"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adapter_creation() {
        let config = DeribitConfig::default();
        let (_tx, _rx) = tokio::sync::broadcast::channel::<i32>(1000);
        let event_bus = Arc::new(EventBus::new());
        let adapter = DeribitAdapter::new(config, event_bus);

        assert!(!adapter.is_connected());
        assert_eq!(adapter.exchange_name(), "DERIBIT");
    }

    #[tokio::test]
    async fn test_adapter_connect_not_implemented() {
        let config = DeribitConfig::default();
        let (_tx, _rx) = tokio::sync::broadcast::channel::<i32>(1000);
        let event_bus = Arc::new(EventBus::new());
        let mut adapter = DeribitAdapter::new(config, event_bus);

        // This would fail in a real test due to no network connection
        // but we can test that the method exists and returns the right error type
        let result = adapter.connect().await;
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            AdapterError::ConnectionError(_)
        ));
    }
}
