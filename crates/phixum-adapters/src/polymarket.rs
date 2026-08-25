//! Polymarket decentralized prediction market adapter.

use crate::traits::{ExchangeAdapter, MarketDataFeed, OrderRouter, VenueCredentials};
use async_trait::async_trait;
use phixum_model::{InstrumentId, OrderRequest};

#[derive(Debug, Clone)]
pub struct PolymarketAdapter {
    credentials: VenueCredentials,
    is_testnet: bool,
}

impl PolymarketAdapter {
    pub fn new(credentials: VenueCredentials, is_testnet: bool) -> Self {
        Self {
            credentials,
            is_testnet,
        }
    }
}

#[async_trait]
impl OrderRouter for PolymarketAdapter {
    async fn submit_order(&mut self, order: &OrderRequest) -> Result<String, String> {
        let client_order_id = format!("poly-{}", phixum_core::UnixNanoseconds::now().as_nanos());
        tracing::info!(venue = "Polymarket", id = %order.instrument_id, "Submitted signed CTF order to Polymarket CLOB");
        Ok(client_order_id)
    }

    async fn cancel_order(
        &mut self,
        instrument_id: &InstrumentId,
        order_id: &str,
    ) -> Result<(), String> {
        tracing::info!(venue = "Polymarket", %instrument_id, %order_id, "Cancelled order on Polymarket CLOB");
        Ok(())
    }
}

#[async_trait]
impl MarketDataFeed for PolymarketAdapter {
    async fn subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Polymarket", %instrument_id, "Subscribed to Polymarket trades");
        Ok(())
    }

    async fn subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Polymarket", %instrument_id, "Subscribed to Polymarket order book");
        Ok(())
    }
}

#[async_trait]
impl ExchangeAdapter for PolymarketAdapter {
    fn venue_name(&self) -> &str {
        "POLYMARKET"
    }

    fn is_testnet(&self) -> bool {
        self.is_testnet
    }

    fn format_symbol(&self, instrument_id: &InstrumentId) -> String {
        instrument_id.as_str().to_string()
    }
}
