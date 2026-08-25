//! Position Bookkeeping and PnL Tracking.
//!
//! Maintains open derivatives position quantity, calculates weighted average entry price,
//! and updates realized and marked-to-market unrealized PnL.

use phixum_model::InstrumentId;
use serde::{Deserialize, Serialize};

/// Direction of position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PositionSide {
    Flat,
    Long,
    Short,
}

/// Open position record with average entry price and PnL tracking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub instrument_id: InstrumentId,
    pub quantity: f64,
    pub avg_entry_price: f64,
    pub realized_pnl: f64,
}

impl Position {
    pub fn new(instrument_id: InstrumentId) -> Self {
        Self {
            instrument_id,
            quantity: 0.0,
            avg_entry_price: 0.0,
            realized_pnl: 0.0,
        }
    }

    pub fn side(&self) -> PositionSide {
        if self.quantity > 1e-9 {
            PositionSide::Long
        } else if self.quantity < -1e-9 {
            PositionSide::Short
        } else {
            PositionSide::Flat
        }
    }

    pub fn apply_fill(&mut self, fill_qty: f64, fill_price: f64) {
        if fill_qty.abs() < 1e-12 {
            return;
        }

        let new_qty = self.quantity + fill_qty;

        // Increasing position or opening new position in same direction
        if (self.quantity >= 0.0 && fill_qty > 0.0) || (self.quantity <= 0.0 && fill_qty < 0.0) {
            let total_cost =
                (self.quantity.abs() * self.avg_entry_price) + (fill_qty.abs() * fill_price);
            self.avg_entry_price = total_cost / new_qty.abs();
            self.quantity = new_qty;
        } else {
            // Reducing position or flipping
            let closing_qty = fill_qty.abs().min(self.quantity.abs());
            let pnl = if self.quantity > 0.0 {
                closing_qty * (fill_price - self.avg_entry_price)
            } else {
                closing_qty * (self.avg_entry_price - fill_price)
            };
            self.realized_pnl += pnl;

            if new_qty.abs() < 1e-9 {
                self.quantity = 0.0;
                self.avg_entry_price = 0.0;
            } else if (self.quantity > 0.0 && new_qty < 0.0)
                || (self.quantity < 0.0 && new_qty > 0.0)
            {
                // Flipped side
                self.quantity = new_qty;
                self.avg_entry_price = fill_price;
            } else {
                // Reduced size, same side
                self.quantity = new_qty;
            }
        }
    }

    pub fn unrealized_pnl(&self, mark_price: f64) -> f64 {
        if self.quantity > 0.0 {
            self.quantity * (mark_price - self.avg_entry_price)
        } else if self.quantity < 0.0 {
            self.quantity.abs() * (self.avg_entry_price - mark_price)
        } else {
            0.0
        }
    }
}
