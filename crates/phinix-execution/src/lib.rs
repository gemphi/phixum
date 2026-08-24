//! phixum-execution — OrderManager, InMemoryMatchingCore, InMemoryMatchingEngine,
//! SandboxExecutionClient, LatencyModel, and InflightCommand.
//!
//! This crate implements order execution functionality including:
//! - In-memory order book matching core
//! - Order management and tracking
//! - Sandbox execution client for paper trading
//! - Latency modeling for realistic simulation

pub mod matching_core;
pub mod matching_engine;
pub mod order_manager;
pub mod sandbox_client;
pub mod latency_model;

pub use latency_model::{LatencyModel, StaticLatencyModel};
pub use matching_core::{BookKind, InMemoryMatchingCore, MatchAction, RestingOrder};
pub use matching_engine::{EngineEvent, InMemoryMatchingEngine, InflightCommand, TradingCommand};
pub use order_manager::{OpenOrder, OrderManager, OrderStats};
pub use sandbox_client::SandboxExecutionClient;
