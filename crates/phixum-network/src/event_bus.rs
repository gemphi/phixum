//! Event bus implementation for lock-free pub/sub communication.
//!
//! The EventBus provides the backbone for communication between components
//! using a mix of crossbeam SPSC channels for hot-path data and tokio broadcast
//! channels for fan-out to multiple subscribers.

use crossbeam_channel::{self, Receiver, Sender};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;

use phixum_model::{FillEvent, InstrumentId, MarketDataTick, OptionChainSlice, PortfolioGreeks};

/// Market data tick event published by exchange adapters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickEvent {
    /// The instrument ID this tick is for
    pub instrument_id: InstrumentId,
    /// Timestamp in nanoseconds
    pub ts_event: u64,
    /// Current bid price (optional)
    pub bid: Option<f64>,
    /// Current ask price (optional)
    pub ask: Option<f64>,
    /// Last trade price (optional)
    pub last: Option<f64>,
    /// Current implied volatility (optional)
    pub iv: Option<f64>,
    /// Underlying price for options
    pub underlying_price: Option<f64>,
}

/// Quote update event published by the QuoteEngine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteUpdate {
    /// Timestamp when quotes were generated
    pub ts_event: u64,
    /// The underlying these quotes are for
    pub underlying: String,
    /// Map of instrument ID to bid/ask prices
    pub quotes: std::collections::HashMap<InstrumentId, QuotePrices>,
}

/// Bid/ask prices for a single instrument.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotePrices {
    /// Bid price
    pub bid: f64,
    /// Ask price
    pub ask: f64,
    /// Bid size
    pub bid_size: f64,
    /// Ask size
    pub ask_size: f64,
}

/// Portfolio Greeks update event published after each recomputation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GreeksUpdate {
    /// Timestamp of the update
    pub ts_event: u64,
    /// Updated portfolio Greeks
    pub portfolio_greeks: PortfolioGreeks,
}

/// Event bus for inter-component communication.
///
/// Uses different channel types for different use cases:
/// - SPSC crossbeam for hot-path (network -> quote engine)
/// - Broadcast tokio for fan-out (fills -> persistence + chain manager)
pub struct EventBus {
    /// SPSC sender for market data ticks to QuoteEngine (hot path)
    pub tick_tx: Sender<TickEvent>,
    /// Broadcast sender for fill events (fan-out to Persistence, Chain Manager)
    pub fill_tx: broadcast::Sender<FillEvent>,
    /// Broadcast sender for Greeks updates (fan-out to gRPC, Persistence)
    pub greeks_tx: broadcast::Sender<GreeksUpdate>,
    /// Broadcast sender for quote updates (fan-out to gRPC)
    pub quote_tx: broadcast::Sender<QuoteUpdate>,
}

impl EventBus {
    /// Create a new EventBus with all channels initialized.
    pub fn new() -> Self {
        // SPSC bounded channel for hot-path market data (capacity 4096 as per requirements)
        let (tick_tx, tick_rx) = crossbeam_channel::bounded(4096);

        // Broadcast channels for fan-out events
        let (fill_tx, _) = broadcast::channel(1000);
        let (greeks_tx, _) = broadcast::channel(1000);
        let (quote_tx, _) = broadcast::channel(1000);

        Self {
            tick_tx,
            fill_tx,
            greeks_tx,
            quote_tx,
        }
    }

    /// Get the receiver for market data ticks.
    ///
    /// This should only be called once as it's an SPSC channel.
    pub fn subscribe_ticks(&self) -> Receiver<TickEvent> {
        // Note: In a real implementation, we'd need to store the receiver
        // This is a simplified version - the actual implementation would
        // store the receiver when creating the EventBus
        panic!("subscribe_ticks must be called during EventBus construction");
    }

    /// Publish a market data tick event.
    pub fn publish_tick(
        &self,
        tick: TickEvent,
    ) -> Result<(), crossbeam_channel::SendError<TickEvent>> {
        self.tick_tx.send(tick)
    }

    /// Subscribe to fill events.
    pub fn subscribe_fills(&self) -> broadcast::Receiver<FillEvent> {
        self.fill_tx.subscribe()
    }

    /// Publish a fill event.
    pub fn publish_fill(
        &self,
        fill: FillEvent,
    ) -> Result<usize, broadcast::error::SendError<FillEvent>> {
        self.fill_tx.send(fill)
    }

    /// Subscribe to Greeks updates.
    pub fn subscribe_greeks(&self) -> broadcast::Receiver<GreeksUpdate> {
        self.greeks_tx.subscribe()
    }

    /// Publish a Greeks update.
    pub fn publish_greeks(
        &self,
        update: GreeksUpdate,
    ) -> Result<usize, broadcast::error::SendError<GreeksUpdate>> {
        self.greeks_tx.send(update)
    }

    /// Subscribe to quote updates.
    pub fn subscribe_quotes(&self) -> broadcast::Receiver<QuoteUpdate> {
        self.quote_tx.subscribe()
    }

    /// Publish a quote update.
    pub fn publish_quote(
        &self,
        update: QuoteUpdate,
    ) -> Result<usize, broadcast::error::SendError<QuoteUpdate>> {
        self.quote_tx.send(update)
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

/// Builder for EventBus to properly handle the SPSC receiver.
pub struct EventBusBuilder {
    tick_rx: Option<Receiver<TickEvent>>,
}

impl EventBusBuilder {
    pub fn new() -> Self {
        Self { tick_rx: None }
    }

    /// Build the EventBus and return both the bus and the tick receiver.
    pub fn build(self) -> (EventBus, Receiver<TickEvent>) {
        let (tick_tx, tick_rx) = crossbeam_channel::bounded(4096);
        let (fill_tx, _) = broadcast::channel(1000);
        let (greeks_tx, _) = broadcast::channel(1000);
        let (quote_tx, _) = broadcast::channel(1000);

        let event_bus = EventBus {
            tick_tx,
            fill_tx,
            greeks_tx,
            quote_tx,
        };

        (event_bus, tick_rx)
    }
}

impl Default for EventBusBuilder {
    fn default() -> Self {
        Self::new()
    }
}
