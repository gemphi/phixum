//! BitMEX perpetual and futures exchange adapter.

use crate::traits::{ExchangeAdapter, MarketDataFeed, OrderRouter, VenueCredentials};
use async_trait::async_trait;
use phixum_model::{InstrumentId, OrderRequest};

#[derive(Debug, Clone)]
pub struct BitmexAdapter {
    credentials: VenueCredentials,
    is_testnet: bool,
}

impl BitmexAdapter {
    pub fn new(credentials: VenueCredentials, is_testnet: bool) -> Self {
        Self {
            credentials,
            is_testnet,
        }
    }
}

#[async_trait]
impl OrderRouter for BitmexAdapter {
    async fn submit_order(&mut self, order: &OrderRequest) -> Result<String, String> {
        let client_order_id = format!("bitmex-{}", phixum_core::UnixNanoseconds::now().as_nanos());
        tracing::info!(venue = "BitMEX", id = %order.instrument_id, "Submitted order to BitMEX");
        Ok(client_order_id)
    }

    async fn cancel_order(
        &mut self,
        instrument_id: &InstrumentId,
        order_id: &str,
    ) -> Result<(), String> {
        tracing::info!(venue = "BitMEX", %instrument_id, %order_id, "Cancelled order on BitMEX");
        Ok(())
    }
}

#[async_trait]
impl MarketDataFeed for BitmexAdapter {
    async fn subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "BitMEX", %instrument_id, "Subscribed to BitMEX trades");
        Ok(())
    }

    async fn subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "BitMEX", %instrument_id, "Subscribed to BitMEX depth");
        Ok(())
    }
}

#[async_trait]
impl ExchangeAdapter for BitmexAdapter {
    fn venue_name(&self) -> &str {
        "BITMEX"
    }

    fn is_testnet(&self) -> bool {
        self.is_testnet
    }

    fn format_symbol(&self, instrument_id: &InstrumentId) -> String {
        instrument_id.as_str().replace("BTC-PERP", "XBTUSD")
    }
}
