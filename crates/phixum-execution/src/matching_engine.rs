//! In-memory matching engine with latency modeling.
//!
//! This module provides the main matching engine that wraps the core
//! matching logic with latency modeling and command processing.

pub mod commands;
pub mod engine;
pub mod inflight;

pub use commands::TradingCommand;
pub use engine::{EngineEvent, InMemoryMatchingEngine, PriceLevelSnapshot};
pub use inflight::InflightCommand;
