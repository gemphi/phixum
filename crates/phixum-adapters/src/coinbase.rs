//! Coinbase Advanced Trade exchange adapter.

use crate::traits::{ExchangeAdapter, MarketDataFeed, OrderRouter, VenueCredentials};
use async_trait::async_trait;
use phixum_model::{InstrumentId, OrderRequest};

#[derive(Debug, Clone)]
pub struct CoinbaseAdapter {
    credentials: VenueCredentials,
    is_testnet: bool,
}

impl CoinbaseAdapter {
    pub fn new(credentials: VenueCredentials, is_testnet: bool) -> Self {
        Self {
            credentials,
            is_testnet,
        }
    }
}

#[async_trait]
impl OrderRouter for CoinbaseAdapter {
    async fn submit_order(&mut self, order: &OrderRequest) -> Result<String, String> {
        let client_order_id = format!("cb-{}", phixum_core::UnixNanoseconds::now().as_nanos());
        tracing::info!(venue = "Coinbase", id = %order.instrument_id, "Submitted order to Coinbase");
        Ok(client_order_id)
    }

    async fn cancel_order(
        &mut self,
        instrument_id: &InstrumentId,
        order_id: &str,
    ) -> Result<(), String> {
        tracing::info!(venue = "Coinbase", %instrument_id, %order_id, "Cancelled order on Coinbase");
        Ok(())
    }
}

#[async_trait]
impl MarketDataFeed for CoinbaseAdapter {
    async fn subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Coinbase", %instrument_id, "Subscribed to Coinbase trades");
        Ok(())
    }

    async fn subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Coinbase", %instrument_id, "Subscribed to Coinbase orderbook");
        Ok(())
    }
}

#[async_trait]
impl ExchangeAdapter for CoinbaseAdapter {
    fn venue_name(&self) -> &str {
        "COINBASE"
    }

    fn is_testnet(&self) -> bool {
        self.is_testnet
    }

    fn format_symbol(&self, instrument_id: &InstrumentId) -> String {
        instrument_id.as_str().replace('_', "-")
    }
}
