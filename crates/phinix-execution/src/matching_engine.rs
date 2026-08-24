//! In-memory matching engine with latency modeling.
//!
//! This module provides the main matching engine that wraps the core
//! matching logic with latency modeling and command processing.

pub mod commands;
pub mod inflight;
pub mod engine;

pub use commands::TradingCommand;
pub use engine::{InMemoryMatchingEngine, EngineEvent};
pub use inflight::InflightCommand;
