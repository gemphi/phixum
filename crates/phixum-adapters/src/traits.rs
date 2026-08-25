//! Common traits and credentials for multi-venue trading adapters.

use async_trait::async_trait;
use phixum_model::{FillEvent, InstrumentId, MarketDataTick, OrderRequest};
use serde::{Deserialize, Serialize};

/// API credentials for authenticating with exchange REST / WebSocket endpoints.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VenueCredentials {
    pub api_key: String,
    pub api_secret: String,
    pub passphrase: Option<String>,
}

impl VenueCredentials {
    pub fn new(api_key: impl Into<String>, api_secret: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            api_secret: api_secret.into(),
            passphrase: None,
        }
    }

    pub fn with_passphrase(mut self, passphrase: impl Into<String>) -> Self {
        self.passphrase = Some(passphrase.into());
        self
    }
}

/// Unified order routing interface.
#[async_trait]
pub trait OrderRouter: Send + Sync {
    async fn submit_order(&mut self, order: &OrderRequest) -> Result<String, String>;
    async fn cancel_order(
        &mut self,
        instrument_id: &InstrumentId,
        order_id: &str,
    ) -> Result<(), String>;
}

/// Unified market data feed subscriber.
#[async_trait]
pub trait MarketDataFeed: Send + Sync {
    async fn subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String>;
    async fn subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String>;
}

/// Unified exchange adapter combining market data and execution.
#[async_trait]
pub trait ExchangeAdapter: OrderRouter + MarketDataFeed {
    fn venue_name(&self) -> &str;
    fn is_testnet(&self) -> bool;
    fn format_symbol(&self, instrument_id: &InstrumentId) -> String;
}
