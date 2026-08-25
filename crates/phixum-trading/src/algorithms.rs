use phixum_model::{InstrumentId, OrderSide};
use serde::{Deserialize, Serialize};

/// Single child order slice produced by an execution algorithm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutionSlice {
    pub instrument_id: InstrumentId,
    pub side: OrderSide,
    pub quantity: f64,
    pub price: f64,
}

/// Time-Weighted Average Price (TWAP) algorithmic order executor.
#[derive(Debug, Clone)]
pub struct TwapExecutor {
    pub instrument_id: InstrumentId,
    pub side: OrderSide,
    pub total_quantity: f64,
    pub total_slices: usize,
    pub current_slice: usize,
    pub slice_quantity: f64,
}

impl TwapExecutor {
    pub fn new(
        instrument_id: InstrumentId,
        side: OrderSide,
        total_quantity: f64,
        total_slices: usize,
    ) -> Self {
        assert!(total_slices > 0, "total_slices must be > 0");
        let slice_quantity = total_quantity / total_slices as f64;
        Self {
            instrument_id,
            side,
            total_quantity,
            total_slices,
            current_slice: 0,
            slice_quantity,
        }
    }

    pub fn is_complete(&self) -> bool {
        self.current_slice >= self.total_slices
    }

    pub fn slices_remaining(&self) -> usize {
        self.total_slices.saturating_sub(self.current_slice)
    }

    pub fn next_slice(&mut self, current_market_price: f64) -> Option<ExecutionSlice> {
        if self.is_complete() {
            return None;
        }

        self.current_slice += 1;
        Some(ExecutionSlice {
            instrument_id: self.instrument_id.clone(),
            side: self.side,
            quantity: self.slice_quantity,
            price: current_market_price,
        })
    }
}

/// Volume-Weighted Average Price (VWAP) algorithmic order executor.
#[derive(Debug, Clone)]
pub struct VwapExecutor {
    pub instrument_id: InstrumentId,
    pub side: OrderSide,
    pub total_quantity: f64,
    pub volume_profile_weights: Vec<f64>,
    pub current_bin: usize,
}

impl VwapExecutor {
    pub fn new(
        instrument_id: InstrumentId,
        side: OrderSide,
        total_quantity: f64,
        volume_profile_weights: Vec<f64>,
    ) -> Self {
        assert!(
            !volume_profile_weights.is_empty(),
            "weights must not be empty"
        );
        Self {
            instrument_id,
            side,
            total_quantity,
            volume_profile_weights,
            current_bin: 0,
        }
    }

    pub fn next_slice(&mut self, current_market_price: f64) -> Option<ExecutionSlice> {
        if self.current_bin >= self.volume_profile_weights.len() {
            return None;
        }

        let total_weight: f64 = self.volume_profile_weights.iter().sum();
        let weight = self.volume_profile_weights[self.current_bin];
        let slice_qty = (weight / total_weight) * self.total_quantity;
        self.current_bin += 1;

        Some(ExecutionSlice {
            instrument_id: self.instrument_id.clone(),
            side: self.side,
            quantity: slice_qty,
            price: current_market_price,
        })
    }
}

/// Iceberg algorithmic order executor hiding total order size.
#[derive(Debug, Clone)]
pub struct IcebergExecutor {
    pub instrument_id: InstrumentId,
    pub side: OrderSide,
    pub total_quantity: f64,
    pub display_quantity: f64,
    pub remaining_quantity: f64,
    pub limit_price: f64,
}

impl IcebergExecutor {
    pub fn new(
        instrument_id: InstrumentId,
        side: OrderSide,
        total_quantity: f64,
        display_quantity: f64,
        limit_price: f64,
    ) -> Self {
        assert!(display_quantity > 0.0, "display_quantity must be > 0");
        Self {
            instrument_id,
            side,
            total_quantity,
            display_quantity,
            remaining_quantity: total_quantity,
            limit_price,
        }
    }

    pub fn next_visible_slice(&mut self) -> Option<ExecutionSlice> {
        if self.remaining_quantity <= 0.0 {
            return None;
        }

        let qty = self.remaining_quantity.min(self.display_quantity);
        self.remaining_quantity -= qty;

        Some(ExecutionSlice {
            instrument_id: self.instrument_id.clone(),
            side: self.side,
            quantity: qty,
            price: self.limit_price,
        })
    }
}
