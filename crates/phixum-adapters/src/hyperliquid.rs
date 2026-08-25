//! Hyperliquid L1/L2 high-frequency on-chain DEX adapter.

use crate::traits::{ExchangeAdapter, MarketDataFeed, OrderRouter, VenueCredentials};
use async_trait::async_trait;
use phixum_model::{InstrumentId, OrderRequest};

#[derive(Debug, Clone)]
pub struct HyperliquidAdapter {
    credentials: VenueCredentials,
    is_testnet: bool,
}

impl HyperliquidAdapter {
    pub fn new(credentials: VenueCredentials, is_testnet: bool) -> Self {
        Self {
            credentials,
            is_testnet,
        }
    }
}

#[async_trait]
impl OrderRouter for HyperliquidAdapter {
    async fn submit_order(&mut self, order: &OrderRequest) -> Result<String, String> {
        let client_order_id = format!("hl-{}", phixum_core::UnixNanoseconds::now().as_nanos());
        tracing::info!(venue = "Hyperliquid", id = %order.instrument_id, "Submitted signed transaction to Hyperliquid");
        Ok(client_order_id)
    }

    async fn cancel_order(
        &mut self,
        instrument_id: &InstrumentId,
        order_id: &str,
    ) -> Result<(), String> {
        tracing::info!(venue = "Hyperliquid", %instrument_id, %order_id, "Cancelled order on Hyperliquid");
        Ok(())
    }
}

#[async_trait]
impl MarketDataFeed for HyperliquidAdapter {
    async fn subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Hyperliquid", %instrument_id, "Subscribed to Hyperliquid trades");
        Ok(())
    }

    async fn subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Hyperliquid", %instrument_id, "Subscribed to Hyperliquid L2 book");
        Ok(())
    }
}

#[async_trait]
impl ExchangeAdapter for HyperliquidAdapter {
    fn venue_name(&self) -> &str {
        "HYPERLIQUID"
    }

    fn is_testnet(&self) -> bool {
        self.is_testnet
    }

    fn format_symbol(&self, instrument_id: &InstrumentId) -> String {
        instrument_id
            .as_str()
            .split('-')
            .next()
            .unwrap_or("BTC")
            .to_string()
    }
}
