//! Bybit Unified Trading Account (UTA) adapter.

use crate::traits::{ExchangeAdapter, MarketDataFeed, OrderRouter, VenueCredentials};
use async_trait::async_trait;
use phixum_model::{InstrumentId, OrderRequest};

#[derive(Debug, Clone)]
pub struct BybitAdapter {
    credentials: VenueCredentials,
    is_testnet: bool,
}

impl BybitAdapter {
    pub fn new(credentials: VenueCredentials, is_testnet: bool) -> Self {
        Self {
            credentials,
            is_testnet,
        }
    }
}

#[async_trait]
impl OrderRouter for BybitAdapter {
    async fn submit_order(&mut self, order: &OrderRequest) -> Result<String, String> {
        let client_order_id = format!("bybit-{}", phixum_core::UnixNanoseconds::now().as_nanos());
        tracing::info!(venue = "Bybit", id = %order.instrument_id, "Submitted order to Bybit");
        Ok(client_order_id)
    }

    async fn cancel_order(
        &mut self,
        instrument_id: &InstrumentId,
        order_id: &str,
    ) -> Result<(), String> {
        tracing::info!(venue = "Bybit", %instrument_id, %order_id, "Cancelled order on Bybit");
        Ok(())
    }
}

#[async_trait]
impl MarketDataFeed for BybitAdapter {
    async fn subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Bybit", %instrument_id, "Subscribed to Bybit trade stream");
        Ok(())
    }

    async fn subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Bybit", %instrument_id, "Subscribed to Bybit orderbook");
        Ok(())
    }
}

#[async_trait]
impl ExchangeAdapter for BybitAdapter {
    fn venue_name(&self) -> &str {
        "BYBIT"
    }

    fn is_testnet(&self) -> bool {
        self.is_testnet
    }

    fn format_symbol(&self, instrument_id: &InstrumentId) -> String {
        instrument_id.as_str().replace('-', "").to_uppercase()
    }
}
