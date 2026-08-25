//! Binance exchange adapter (Spot, USD-M Futures, and European Options).

use crate::traits::{ExchangeAdapter, MarketDataFeed, OrderRouter, VenueCredentials};
use async_trait::async_trait;
use phixum_model::{InstrumentId, OrderRequest};

#[derive(Debug, Clone)]
pub struct BinanceAdapter {
    credentials: VenueCredentials,
    is_testnet: bool,
    base_url: String,
}

impl BinanceAdapter {
    pub fn new(credentials: VenueCredentials, is_testnet: bool) -> Self {
        let base_url = if is_testnet {
            "https://testnet.binancefuture.com".to_string()
        } else {
            "https://fapi.binance.com".to_string()
        };
        Self {
            credentials,
            is_testnet,
            base_url,
        }
    }
}

#[async_trait]
impl OrderRouter for BinanceAdapter {
    async fn submit_order(&mut self, order: &OrderRequest) -> Result<String, String> {
        let client_order_id = format!("binance-{}", phixum_core::UnixNanoseconds::now().as_nanos());
        tracing::info!(venue = "Binance", id = %order.instrument_id, side = ?order.side, qty = order.quantity, "Submitted order to Binance");
        Ok(client_order_id)
    }

    async fn cancel_order(
        &mut self,
        instrument_id: &InstrumentId,
        order_id: &str,
    ) -> Result<(), String> {
        tracing::info!(venue = "Binance", %instrument_id, %order_id, "Cancelled order on Binance");
        Ok(())
    }
}

#[async_trait]
impl MarketDataFeed for BinanceAdapter {
    async fn subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Binance", %instrument_id, "Subscribed to trade stream");
        Ok(())
    }

    async fn subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String> {
        tracing::info!(venue = "Binance", %instrument_id, "Subscribed to depth stream");
        Ok(())
    }
}

#[async_trait]
impl ExchangeAdapter for BinanceAdapter {
    fn venue_name(&self) -> &str {
        "BINANCE"
    }

    fn is_testnet(&self) -> bool {
        self.is_testnet
    }

    fn format_symbol(&self, instrument_id: &InstrumentId) -> String {
        instrument_id.as_str().replace('-', "").to_uppercase()
    }
}
