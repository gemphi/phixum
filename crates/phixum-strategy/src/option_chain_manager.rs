use std::collections::HashMap;

use chrono::NaiveDate;
use phixum_model::OptionChainSlice;

/// Maintains option chain snapshots keyed by expiry.
#[derive(Debug, Default, Clone)]
pub struct OptionChainManager {
    chains: HashMap<NaiveDate, OptionChainSlice>,
}

impl OptionChainManager {
    /// Creates an empty option chain manager.
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores or replaces a chain snapshot.
    pub fn update_chain(&mut self, chain: OptionChainSlice) {
        self.chains.insert(chain.expiry, chain);
    }

    /// Reads a chain snapshot by expiry.
    pub fn get_chain(&self, expiry: &NaiveDate) -> Option<&OptionChainSlice> {
        self.chains.get(expiry)
    }

    /// Returns the number of managed expiries.
    pub fn expiry_count(&self) -> usize {
        self.chains.len()
    }
}
