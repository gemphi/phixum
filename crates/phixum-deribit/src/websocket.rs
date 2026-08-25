//! WebSocket client for Deribit real-time data.
//!
//! This module provides WebSocket connectivity for real-time market data,
//! order updates, and trade notifications from Deribit.

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::{interval, sleep};
use tokio_tungstenite::{connect_async, tungstenite::Message, MaybeTlsStream, WebSocketStream};
use tracing::{debug, error, info, warn};

use super::{DeribitConfig, DeribitTicker};
use phixum_network::EventBus;

/// WebSocket client for Deribit real-time data.
pub struct DeribitWebSocketClient {
    /// Configuration
    config: DeribitConfig,
    /// Event bus
    event_bus: Arc<EventBus>,
    /// WebSocket stream
    ws_stream: Option<WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>>,
    /// Subscribed channels
    subscribed_channels: HashSet<String>,
    /// Is connected
    connected: bool,
    /// Access token
    access_token: Option<String>,
}

impl std::fmt::Debug for DeribitWebSocketClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeribitWebSocketClient")
            .field("config", &self.config)
            .field("event_bus", &"<EventBus>")
            .field(
                "ws_stream",
                &self.ws_stream.as_ref().map(|_| "<WebSocketStream>"),
            )
            .field("subscribed_channels", &self.subscribed_channels)
            .field("connected", &self.connected)
            .field("access_token", &self.access_token)
            .finish()
    }
}

impl DeribitWebSocketClient {
    /// Create a new WebSocket client.
    ///
    /// # Arguments
    /// * `config` - Deribit configuration
    /// * `event_bus` - Event bus for publishing events
    ///
    /// # Returns
    /// A new WebSocket client
    pub fn new(config: DeribitConfig, event_bus: Arc<EventBus>) -> Self {
        Self {
            config,
            event_bus,
            ws_stream: None,
            subscribed_channels: HashSet::new(),
            connected: false,
            access_token: None,
        }
    }

    /// Connect to the WebSocket.
    ///
    /// # Returns
    /// * `Ok(())` if connection succeeds
    /// * `Err(String)` if connection fails
    pub async fn connect(&mut self) -> Result<(), String> {
        info!("Connecting to Deribit WebSocket: {}", self.config.ws_url());

        let (ws_stream, _) = connect_async(&self.config.ws_url())
            .await
            .map_err(|e| format!("Failed to connect to WebSocket: {}", e))?;

        self.ws_stream = Some(ws_stream);
        self.connected = true;

        info!("Successfully connected to Deribit WebSocket");
        Ok(())
    }

    /// Disconnect from the WebSocket.
    pub async fn disconnect(&mut self) {
        if let Some(mut ws_stream) = self.ws_stream.take() {
            let _ = ws_stream.close(None).await;
        }
        self.connected = false;
        self.subscribed_channels.clear();
        info!("Disconnected from Deribit WebSocket");
    }

    /// Authenticate with the WebSocket.
    ///
    /// # Returns
    /// * `Ok(())` if authentication succeeds
    /// * `Err(String)` if authentication fails
    pub async fn authenticate(&mut self) -> Result<(), String> {
        if self.config.api_key.is_none() || self.config.api_secret.is_none() {
            return Err("API credentials not configured".to_string());
        }

        let auth_msg = json!({
            "id": 1,
            "method": "public/auth",
            "params": {
                "grant_type": "client_credentials",
                "client_id": self.config.api_key.as_ref().unwrap(),
                "client_secret": self.config.api_secret.as_ref().unwrap()
            }
        });

        self.send_message(&auth_msg).await?;

        // Wait for authentication response
        if let Some(response) = self.wait_for_message("public/auth", 10).await? {
            if let Some(access_token) = response["result"]["access_token"].as_str() {
                self.access_token = Some(access_token.to_string());
                info!("Successfully authenticated with WebSocket");
                return Ok(());
            }
        }

        Err("Authentication failed".to_string())
    }

    /// Subscribe to a channel.
    ///
    /// # Arguments
    /// * `channel` - Channel name to subscribe to
    ///
    /// # Returns
    /// * `Ok(())` if subscription succeeds
    /// * `Err(String)` if subscription fails
    pub async fn subscribe(&mut self, channel: &str) -> Result<(), String> {
        if self.subscribed_channels.contains(channel) {
            debug!("Already subscribed to channel: {}", channel);
            return Ok(());
        }

        let subscribe_msg = json!({
            "id": self.subscribed_channels.len() + 2,
            "method": "public/subscribe",
            "params": {
                "channels": [channel]
            }
        });

        self.send_message(&subscribe_msg).await?;

        // Wait for subscription confirmation
        if let Some(_response) = self.wait_for_message("public/subscribe", 5).await? {
            self.subscribed_channels.insert(channel.to_string());
            debug!("Successfully subscribed to channel: {}", channel);
            Ok(())
        } else {
            Err(format!("Failed to subscribe to channel: {}", channel))
        }
    }

    /// Unsubscribe from a channel.
    ///
    /// # Arguments
    /// * `channel` - Channel name to unsubscribe from
    ///
    /// # Returns
    /// * `Ok(())` if unsubscription succeeds
    /// * `Err(String)` if unsubscription fails
    pub async fn unsubscribe(&mut self, channel: &str) -> Result<(), String> {
        if !self.subscribed_channels.contains(channel) {
            debug!("Not subscribed to channel: {}", channel);
            return Ok(());
        }

        let unsubscribe_msg = json!({
            "id": self.subscribed_channels.len() + 100,
            "method": "public/unsubscribe",
            "params": {
                "channels": [channel]
            }
        });

        self.send_message(&unsubscribe_msg).await?;

        self.subscribed_channels.remove(channel);
        debug!("Unsubscribed from channel: {}", channel);
        Ok(())
    }

    /// Start the message processing loop.
    ///
    /// This method runs indefinitely, processing incoming messages
    /// and publishing events to the event bus.
    pub async fn start_message_loop(&mut self) -> Result<(), String> {
        if !self.connected {
            return Err("Not connected to WebSocket".to_string());
        }

        info!("Starting WebSocket message processing loop");

        let mut heartbeat_interval =
            interval(Duration::from_secs(self.config.heartbeat_interval_secs));

        loop {
            tokio::select! {
                // Process WebSocket messages
                message_result = self.receive_message() => {
                    match message_result {
                        Ok(Some(message)) => {
                            if let Err(e) = self.handle_message(message).await {
                                warn!("Failed to handle WebSocket message: {}", e);
                            }
                        }
                        Ok(None) => {
                            warn!("WebSocket connection closed");
                            break;
                        }
                        Err(e) => {
                            error!("WebSocket error: {}", e);
                            break;
                        }
                    }
                }

                // Send heartbeat
                _ = heartbeat_interval.tick() => {
                    if let Err(e) = self.send_heartbeat().await {
                        warn!("Failed to send heartbeat: {}", e);
                    }
                }
            }
        }

        Err("WebSocket message loop ended".to_string())
    }

    /// Send a message to the WebSocket.
    ///
    /// # Arguments
    /// * `message` - JSON message to send
    ///
    /// # Returns
    /// * `Ok(())` if message is sent successfully
    /// * `Err(String)` if sending fails
    async fn send_message(&mut self, message: &Value) -> Result<(), String> {
        if let Some(ws_stream) = &mut self.ws_stream {
            let message_str = message.to_string();
            debug!("Sending WebSocket message: {}", message_str);

            ws_stream
                .send(Message::Text(message_str))
                .await
                .map_err(|e| format!("Failed to send WebSocket message: {}", e))
        } else {
            Err("WebSocket not connected".to_string())
        }
    }

    /// Receive a message from the WebSocket.
    ///
    /// # Returns
    /// * `Ok(Some(Value))` - Received message
    /// * `Ok(None)` - Connection closed
    /// * `Err(String)` - Error receiving message
    async fn receive_message(&mut self) -> Result<Option<Value>, String> {
        if let Some(ws_stream) = &mut self.ws_stream {
            match ws_stream.next().await {
                Some(Ok(Message::Text(text))) => {
                    let json_value: Value = serde_json::from_str(&text)
                        .map_err(|e| format!("Failed to parse JSON message: {}", e))?;
                    Ok(Some(json_value))
                }
                Some(Ok(Message::Close(_))) => {
                    debug!("WebSocket close message received");
                    Ok(None)
                }
                Some(Ok(_)) => {
                    // Ignore other message types (binary, ping, pong)
                    Ok(None)
                }
                Some(Err(e)) => Err(format!("WebSocket error: {}", e)),
                None => {
                    debug!("WebSocket stream ended");
                    Ok(None)
                }
            }
        } else {
            Err("WebSocket not connected".to_string())
        }
    }

    /// Wait for a specific message type.
    ///
    /// # Arguments
    /// * `method` - The method name to wait for
    /// * `timeout_secs` - Timeout in seconds
    ///
    /// # Returns
    /// * `Ok(Some(Value))` - The received message
    /// * `Ok(None)` - Timeout
    /// * `Err(String)` - Error waiting for message
    async fn wait_for_message(
        &mut self,
        method: &str,
        timeout_secs: u64,
    ) -> Result<Option<Value>, String> {
        let timeout = Duration::from_secs(timeout_secs);
        let start_time = std::time::Instant::now();

        while start_time.elapsed() < timeout {
            if let Some(message) = self.receive_message().await? {
                if let Some(msg_method) = message.get("method").and_then(|m| m.as_str()) {
                    if msg_method == method {
                        return Ok(Some(message));
                    }
                }
            }

            // Small delay to avoid busy waiting
            sleep(Duration::from_millis(10)).await;
        }

        Ok(None)
    }

    /// Handle an incoming WebSocket message.
    ///
    /// # Arguments
    /// * `message` - The received message
    ///
    /// # Returns
    /// * `Ok(())` if message is handled successfully
    /// * `Err(String)` if handling fails
    async fn handle_message(&mut self, message: Value) -> Result<(), String> {
        debug!("Received WebSocket message: {}", message);

        // Handle different message types
        if let Some(method) = message.get("method").and_then(|m| m.as_str()) {
            match method {
                "ticker" => self.handle_ticker_message(message).await?,
                "orderbook" => self.handle_orderbook_message(message).await?,
                "trades" => self.handle_trades_message(message).await?,
                "user.order" => self.handle_user_order_message(message).await?,
                "user.trades" => self.handle_user_trades_message(message).await?,
                "heartbeat" => self.handle_heartbeat_message(message).await?,
                _ => debug!("Unhandled message method: {}", method),
            }
        }

        Ok(())
    }

    /// Handle a ticker message.
    async fn handle_ticker_message(&mut self, message: Value) -> Result<(), String> {
        if let Some(data) = message.get("data") {
            let ticker: DeribitTicker = serde_json::from_value(data.clone())
                .map_err(|e| format!("Failed to parse ticker data: {}", e))?;

            if let Some(tick_event) = ticker.to_tick_event() {
                let _ = self.event_bus.publish_tick(tick_event);
            }
        }
        Ok(())
    }

    /// Handle an orderbook message.
    async fn handle_orderbook_message(&mut self, _message: Value) -> Result<(), String> {
        debug!("Received orderbook message");
        // Order book handling would be implemented here
        Ok(())
    }

    /// Handle a trades message.
    async fn handle_trades_message(&mut self, _message: Value) -> Result<(), String> {
        debug!("Received trades message");
        // Public trades handling would be implemented here
        Ok(())
    }

    /// Handle a user order message.
    async fn handle_user_order_message(&mut self, _message: Value) -> Result<(), String> {
        debug!("Received user order message");
        // User order updates handling would be implemented here
        Ok(())
    }

    /// Handle a user trades message.
    async fn handle_user_trades_message(&mut self, _message: Value) -> Result<(), String> {
        debug!("Received user trades message");
        // User trades (fills) handling would be implemented here
        Ok(())
    }

    /// Handle a heartbeat message.
    async fn handle_heartbeat_message(&mut self, message: Value) -> Result<(), String> {
        debug!("Received heartbeat: {:?}", message);
        Ok(())
    }

    /// Send a heartbeat message.
    async fn send_heartbeat(&mut self) -> Result<(), String> {
        let heartbeat_msg = json!({
            "id": 999,
            "method": "public/test",
            "params": {}
        });

        self.send_message(&heartbeat_msg).await
    }

    /// Check if connected to the WebSocket.
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// Get the number of subscribed channels.
    pub fn subscription_count(&self) -> usize {
        self.subscribed_channels.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_websocket_client_creation() {
        let config = DeribitConfig::default();
        let (_tx, _rx) = tokio::sync::broadcast::channel::<i32>(1000);
        let event_bus = Arc::new(EventBus::new());
        let client = DeribitWebSocketClient::new(config, event_bus);

        assert!(!client.is_connected());
        assert_eq!(client.subscription_count(), 0);
    }
}
