//! phixum-deribit — Deribit exchange adapter: HTTP client, WS data feed, WS execution.
//!
//! This crate implements the ExchangeAdapter trait for Deribit, providing
//! both HTTP API access and WebSocket connectivity for market data and order execution.

pub mod config;
pub mod adapter;
pub mod websocket;
pub mod http_client;
pub mod data_types;

pub use adapter::DeribitAdapter;
pub use config::{DeribitConfig, DeribitEnvironment};
pub use data_types::{
    DeribitAccountSummary, DeribitInstrument, DeribitOrder, DeribitOrderBook, DeribitPosition,
    DeribitTicker, DeribitTrade, DvolvUpdate, WebSocketMessage,
};
pub use http_client::DeribitHttpClient;
pub use websocket::DeribitWebSocketClient;
