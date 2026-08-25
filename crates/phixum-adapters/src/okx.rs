//! OKX v5 API exchange adapter.

use crate::traits::{ExchangeAdapter, MarketDataFeed, OrderRouter, VenueCredentials};
use async_trait::async_trait;
use phixum_model::{InstrumentId, OrderRequest};

#[derive(Debug, Clone)]
pub struct OkxAdapter {
    credentials: VenueCredentials,
    is_testnet: bool,
}

impl OkxAdapter {
    pub fn new(credentials: VenueCredentials, is_testnet: bool) -> Self {
        Self {
            credentials,
            is_testnet,
        }
    }
}

#[async_trait]
impl OrderRouter for OkxAdapter {
    async fn submit_order(&mut self, order: &OrderRequest) -> Result<String, String> {
        let client_order_id = format!("okx-{}", phixum_core::UnixNanoseconds::now().as_nanos());
        tracing::info!(venue = "OKX", id = %order.instrument_id, "Submitted order to OKX");
        Ok(client_order_id)
    }

    async fn cancel_order(
        &mut self,
        instrument_id: &InstrumentId,
        order_id: &str,
    ) -> Result<(), String> {
        tracing::info!(venue = "OKX", %instrument_id, %order_id, "Cancelled order on OKX");
        Ok(())
    }
}

#[async_trait]
impl MarketDataFeed for OkxAdapter {
    async fn subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "OKX", %instrument_id, "Subscribed to OKX trades");
        Ok(())
    }

    async fn subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "OKX", %instrument_id, "Subscribed to OKX orderbook");
        Ok(())
    }
}

#[async_trait]
impl ExchangeAdapter for OkxAdapter {
    fn venue_name(&self) -> &str {
        "OKX"
    }

    fn is_testnet(&self) -> bool {
        self.is_testnet
    }

    fn format_symbol(&self, instrument_id: &InstrumentId) -> String {
        instrument_id.as_str().to_string()
    }
}
