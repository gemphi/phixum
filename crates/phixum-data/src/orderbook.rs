use phixum_model::InstrumentId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Single price level in the order book.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BookLevel {
    pub price: f64,
    pub size: f64,
}

/// Top-of-book Best Bid and Offer (BBO).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BestBidAsk {
    pub best_bid: f64,
    pub best_bid_size: f64,
    pub best_ask: f64,
    pub best_ask_size: f64,
}

impl BestBidAsk {
    pub fn mid_price(&self) -> f64 {
        (self.best_bid + self.best_ask) / 2.0
    }

    pub fn spread(&self) -> f64 {
        self.best_ask - self.best_bid
    }
}

/// L2 Order book with sorted BTreeMap depth.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookL2 {
    pub instrument_id: InstrumentId,
    bids: BTreeMap<ordered_float::OrderedFloat<f64>, f64>,
    asks: BTreeMap<ordered_float::OrderedFloat<f64>, f64>,
}

impl OrderBookL2 {
    pub fn new(instrument_id: InstrumentId) -> Self {
        Self {
            instrument_id,
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }

    pub fn update_bid(&mut self, price: f64, size: f64) {
        let key = ordered_float::OrderedFloat(price);
        if size <= 0.0 {
            self.bids.remove(&key);
        } else {
            self.bids.insert(key, size);
        }
    }

    pub fn update_ask(&mut self, price: f64, size: f64) {
        let key = ordered_float::OrderedFloat(price);
        if size <= 0.0 {
            self.asks.remove(&key);
        } else {
            self.asks.insert(key, size);
        }
    }

    pub fn best_bid_ask(&self) -> Option<BestBidAsk> {
        let (&best_bid, &best_bid_size) = self.bids.iter().next_back()?;
        let (&best_ask, &best_ask_size) = self.asks.iter().next()?;
        Some(BestBidAsk {
            best_bid: best_bid.into_inner(),
            best_bid_size,
            best_ask: best_ask.into_inner(),
            best_ask_size,
        })
    }

    pub fn depth(&self, levels: usize) -> (Vec<BookLevel>, Vec<BookLevel>) {
        let bid_levels = self
            .bids
            .iter()
            .rev()
            .take(levels)
            .map(|(p, s)| BookLevel {
                price: p.into_inner(),
                size: *s,
            })
            .collect();
        let ask_levels = self
            .asks
            .iter()
            .take(levels)
            .map(|(p, s)| BookLevel {
                price: p.into_inner(),
                size: *s,
            })
            .collect();
        (bid_levels, ask_levels)
    }

    pub fn clear(&mut self) {
        self.bids.clear();
        self.asks.clear();
    }
}
