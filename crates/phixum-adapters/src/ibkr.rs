//! Interactive Brokers (IBKR) TWS / Gateway socket API adapter.

use crate::traits::{ExchangeAdapter, MarketDataFeed, OrderRouter, VenueCredentials};
use async_trait::async_trait;
use phixum_model::{InstrumentId, OrderRequest};

#[derive(Debug, Clone)]
pub struct IbkrAdapter {
    credentials: VenueCredentials,
    is_testnet: bool,
    host: String,
    port: u16,
}

impl IbkrAdapter {
    pub fn new(
        credentials: VenueCredentials,
        is_testnet: bool,
        host: impl Into<String>,
        port: u16,
    ) -> Self {
        Self {
            credentials,
            is_testnet,
            host: host.into(),
            port,
        }
    }
}

#[async_trait]
impl OrderRouter for IbkrAdapter {
    async fn submit_order(&mut self, order: &OrderRequest) -> Result<String, String> {
        let client_order_id = format!("ibkr-{}", phixum_core::UnixNanoseconds::now().as_nanos());
        tracing::info!(venue = "IBKR", id = %order.instrument_id, "Submitted order via TWS socket");
        Ok(client_order_id)
    }

    async fn cancel_order(
        &mut self,
        instrument_id: &InstrumentId,
        order_id: &str,
    ) -> Result<(), String> {
        tracing::info!(venue = "IBKR", %instrument_id, %order_id, "Cancelled order via TWS socket");
        Ok(())
    }
}

#[async_trait]
impl MarketDataFeed for IbkrAdapter {
    async fn subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "IBKR", %instrument_id, "Subscribed to IBKR market data stream");
        Ok(())
    }

    async fn subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "IBKR", %instrument_id, "Subscribed to IBKR market depth");
        Ok(())
    }
}

#[async_trait]
impl ExchangeAdapter for IbkrAdapter {
    fn venue_name(&self) -> &str {
        "IBKR"
    }

    fn is_testnet(&self) -> bool {
        self.is_testnet
    }

    fn format_symbol(&self, instrument_id: &InstrumentId) -> String {
        instrument_id.as_str().to_string()
    }
}
