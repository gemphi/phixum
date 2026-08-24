//! Exchange adapter trait for multi-exchange support.
//!
//! This trait defines the interface that all exchange adapters must implement,
//! enabling the core trading engine to work with different exchanges without
//! modification.

use std::collections::HashMap;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use thiserror::Error;

use phixum_model::{
    InstrumentId, OrderRequest, OrderSide, OrderType, CryptoOption,
};

/// Error types for exchange adapter operations.
#[derive(Debug, Clone, Error, Serialize, Deserialize)]
pub enum AdapterError {
    #[error("Connection error: {0}")]
    ConnectionError(String),
    
    #[error("Authentication error: {0}")]
    AuthenticationError(String),
    
    #[error("Order submission failed: {0}")]
    OrderSubmissionError(String),
    
    #[error("Order cancellation failed: {0}")]
    OrderCancellationError(String),
    
    #[error("Order amendment failed: {0}")]
    OrderAmendmentError(String),
    
    #[error("Data retrieval error: {0}")]
    DataRetrievalError(String),
    
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
    
    #[error("Invalid request: {0}")]
    InvalidRequest(String),
    
    #[error("Exchange error: {code} - {message}")]
    ExchangeError { code: String, message: String },
}

/// Account summary information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountSummary {
    /// Available collateral in USD
    pub available_collateral_usd: f64,
    /// Total balance in USD
    pub total_balance_usd: f64,
    /// Margin used in USD
    pub margin_used_usd: f64,
    /// Account currency
    pub currency: String,
}

/// Position information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    /// Instrument ID
    pub instrument_id: InstrumentId,
    /// Position size (positive for long, negative for short)
    pub size: f64,
    /// Average entry price
    pub entry_price: f64,
    /// Current market value
    pub market_value: f64,
    /// Unrealized PnL
    pub unrealized_pnl: f64,
    /// Side of the position
    pub side: OrderSide,
}

/// Open order information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenOrder {
    /// Client order ID
    pub client_order_id: Uuid,
    /// Exchange order ID
    pub exchange_order_id: String,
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
    /// Order status
    pub status: String,
    /// Timestamp in nanoseconds
    pub ts_event: u64,
}

/// Trait that all exchange adapters must implement.
///
/// This provides a uniform interface for the core trading engine to interact
/// with different exchanges (Deribit, Bybit, OKX, etc.).
#[async_trait]
pub trait ExchangeAdapter: Send + Sync {
    /// Connect to the exchange.
    async fn connect(&mut self) -> Result<(), AdapterError>;

    /// Disconnect from the exchange.
    async fn disconnect(&mut self) -> Result<(), AdapterError>;

    /// Subscribe to ticker data for an instrument.
    async fn subscribe_ticker(&mut self, instrument_id: &InstrumentId) -> Result<(), AdapterError>;

    /// Subscribe to order book data for an instrument.
    async fn subscribe_order_book(&mut self, instrument_id: &InstrumentId) -> Result<(), AdapterError>;

    /// Place a new order.
    async fn place_order(&mut self, order: OrderRequest) -> Result<String, AdapterError>;

    /// Cancel an existing order.
    async fn cancel_order(&mut self, client_order_id: &str) -> Result<(), AdapterError>;

    /// Amend an existing order.
    async fn amend_order(
        &mut self,
        client_order_id: &str,
        new_price: f64,
        new_qty: f64,
    ) -> Result<(), AdapterError>;

    /// Get all available instruments for an underlying.
    async fn get_instruments(&self, underlying: &str) -> Result<Vec<CryptoOption>, AdapterError>;

    /// Get account summary information.
    async fn get_account_summary(&self) -> Result<AccountSummary, AdapterError>;

    /// Get current positions.
    async fn get_positions(&self) -> Result<Vec<Position>, AdapterError>;

    /// Get open orders.
    async fn get_open_orders(&self) -> Result<Vec<OpenOrder>, AdapterError>;

    /// Cancel all open orders.
    async fn cancel_all_orders(&mut self) -> Result<(), AdapterError>;

    /// Check if the adapter is connected.
    fn is_connected(&self) -> bool;

    /// Get the exchange name.
    fn exchange_name(&self) -> &'static str;
}

/// Configuration for exchange adapters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExchangeConfig {
    /// Exchange name
    pub name: String,
    /// API key (optional, can be loaded from environment)
    pub api_key: Option<String>,
    /// API secret (optional, can be loaded from environment)
    pub api_secret: Option<String>,
    /// Environment (mainnet, testnet, etc.)
    pub environment: String,
    /// WebSocket URL
    pub ws_url: String,
    /// HTTP base URL
    pub http_base_url: String,
    /// Heartbeat interval in seconds
    pub heartbeat_interval_secs: u64,
    /// Maximum number of retries
    pub max_retries: u32,
    /// Initial retry delay in milliseconds
    pub retry_delay_initial_ms: u64,
    /// Maximum retry delay in milliseconds
    pub retry_delay_max_ms: u64,
}

impl Default for ExchangeConfig {
    fn default() -> Self {
        Self {
            name: "unknown".to_string(),
            api_key: None,
            api_secret: None,
            environment: "testnet".to_string(),
            ws_url: "".to_string(),
            http_base_url: "".to_string(),
            heartbeat_interval_secs: 30,
            max_retries: 3,
            retry_delay_initial_ms: 1000,
            retry_delay_max_ms: 30000,
        }
    }
}
