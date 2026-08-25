//! phixum-network - infrastructure primitives: InfallibleMutex, InfallibleRwLock,
//! PriorityQueue, ExchangeAdapter trait, and EventBus.

use std::cmp::Ordering as CmpOrdering;
use std::collections::BinaryHeap;
use std::hash::Hash;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, RwLock};
use std::task::{Context, Poll};

use arc_swap::ArcSwap;
use crossbeam_channel::{self, Receiver, Sender};
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, mpsc};
use uuid::Uuid;

use phixum_model::{FillEvent, InstrumentId, MarketDataTick, OrderRequest, OrderSide};

pub mod event_bus;
pub mod exchange_adapter;
pub mod priority_queue;

// Re-export key types for convenience
pub use event_bus::{EventBus, GreeksUpdate, QuoteUpdate, TickEvent};
pub use exchange_adapter::{
    AccountSummary, AdapterError, ExchangeAdapter, ExchangeConfig, OpenOrder, Position,
};
pub use priority_queue::{PrioritisedItem, PriorityQueue};

/// Infallible mutex wrapper that panics on lock poisoning.
///
/// This follows the diem-infallible philosophy: if a lock is poisoned,
/// the thread that poisoned it already panicked, indicating an undefined
/// system state. The correct response is to crash fast rather than
/// propagate the poisoned state.
#[derive(Debug)]
pub struct InfallibleMutex<T>(Mutex<T>);

impl<T> InfallibleMutex<T> {
    /// Create a new InfallibleMutex
    pub fn new(data: T) -> Self {
        Self(Mutex::new(data))
    }

    /// Lock the mutex, panicking if poisoned
    pub fn lock(&self) -> std::sync::MutexGuard<T> {
        self.0
            .lock()
            .expect("infallible: lock cannot be poisoned in correct code")
    }
}

/// Infallible RwLock wrapper that panics on lock poisoning.
#[derive(Debug)]
pub struct InfallibleRwLock<T>(RwLock<T>);

impl<T> InfallibleRwLock<T> {
    /// Create a new InfallibleRwLock
    pub fn new(data: T) -> Self {
        Self(RwLock::new(data))
    }

    /// Lock for reading, panicking if poisoned
    pub fn read(&self) -> std::sync::RwLockReadGuard<T> {
        self.0
            .read()
            .expect("infallible: lock cannot be poisoned in correct code")
    }

    /// Lock for writing, panicking if poisoned
    pub fn write(&self) -> std::sync::RwLockWriteGuard<T> {
        self.0
            .write()
            .expect("infallible: lock cannot be poisoned in correct code")
    }
}

/// Type alias for shared option chain snapshots using ArcSwap for lock-free reads
pub type SharedChain =
    ArcSwap<std::collections::HashMap<chrono::NaiveDate, phixum_model::OptionChainSlice>>;

/// Type alias for shared portfolio Greeks snapshots using ArcSwap for lock-free reads
pub type SharedGreeks = ArcSwap<phixum_model::PortfolioGreeks>;

/// Type alias for shared strategy parameters using ArcSwap for lock-free reads
pub type SharedParams<T> = ArcSwap<T>;
