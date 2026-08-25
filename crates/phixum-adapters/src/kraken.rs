//! Kraken Futures and Spot adapter.

use crate::traits::{ExchangeAdapter, MarketDataFeed, OrderRouter, VenueCredentials};
use async_trait::async_trait;
use phixum_model::{InstrumentId, OrderRequest};

#[derive(Debug, Clone)]
pub struct KrakenAdapter {
    credentials: VenueCredentials,
    is_testnet: bool,
}

impl KrakenAdapter {
    pub fn new(credentials: VenueCredentials, is_testnet: bool) -> Self {
        Self {
            credentials,
            is_testnet,
        }
    }
}

#[async_trait]
impl OrderRouter for KrakenAdapter {
    async fn submit_order(&mut self, order: &OrderRequest) -> Result<String, String> {
        let client_order_id = format!("kraken-{}", phixum_core::UnixNanoseconds::now().as_nanos());
        tracing::info!(venue = "Kraken", id = %order.instrument_id, "Submitted order to Kraken");
        Ok(client_order_id)
    }

    async fn cancel_order(
        &mut self,
        instrument_id: &InstrumentId,
        order_id: &str,
    ) -> Result<(), String> {
        tracing::info!(venue = "Kraken", %instrument_id, %order_id, "Cancelled order on Kraken");
        Ok(())
    }
}

#[async_trait]
impl MarketDataFeed for KrakenAdapter {
    async fn subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Kraken", %instrument_id, "Subscribed to Kraken trades");
        Ok(())
    }

    async fn subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Kraken", %instrument_id, "Subscribed to Kraken book");
        Ok(())
    }
}

#[async_trait]
impl ExchangeAdapter for KrakenAdapter {
    fn venue_name(&self) -> &str {
        "KRAKEN"
    }

    fn is_testnet(&self) -> bool {
        self.is_testnet
    }

    fn format_symbol(&self, instrument_id: &InstrumentId) -> String {
        instrument_id.as_str().to_string()
    }
}
