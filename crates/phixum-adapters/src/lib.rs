//! phixum-adapters — Multi-venue exchange execution and market data adapters.
//!
//! Provides unified REST and WebSocket adapter connectors for Binance, Bybit, OKX,
//! Hyperliquid, Coinbase, Kraken, BitMEX, Interactive Brokers (IBKR), and Polymarket.

#![allow(dead_code)]

pub mod binance;
pub mod bitmex;
pub mod bybit;
pub mod coinbase;
pub mod hyperliquid;
pub mod ibkr;
pub mod kraken;
pub mod okx;
pub mod polymarket;
pub mod traits;

pub use binance::BinanceAdapter;
pub use bitmex::BitmexAdapter;
pub use bybit::BybitAdapter;
pub use coinbase::CoinbaseAdapter;
pub use hyperliquid::HyperliquidAdapter;
pub use ibkr::IbkrAdapter;
pub use kraken::KrakenAdapter;
pub use okx::OkxAdapter;
pub use polymarket::PolymarketAdapter;
pub use traits::{ExchangeAdapter, MarketDataFeed, OrderRouter, VenueCredentials};

#[cfg(test)]
mod tests {
    use super::*;
    use phixum_model::{InstrumentId, OrderRequest, OrderSide};

    #[tokio::test]
    async fn test_binance_adapter_order_routing() {
        let creds = VenueCredentials::new("test-key", "test-secret");
        let mut adapter = BinanceAdapter::new(creds, true);
        let order = OrderRequest::limit(
            InstrumentId::new("BTCUSDT".to_string()),
            OrderSide::Buy,
            1.0,
            65000.0,
            1,
        );
        let res = adapter.submit_order(&order).await;
        assert!(res.is_ok());
    }

    #[tokio::test]
    async fn test_hyperliquid_adapter_feed() {
        let creds = VenueCredentials::new("0xWallet", "0xPrivate");
        let adapter = HyperliquidAdapter::new(creds, true);
        let id = InstrumentId::new("BTC-PERP".to_string());
        assert_eq!(adapter.format_symbol(&id), "BTC");
    }
}
