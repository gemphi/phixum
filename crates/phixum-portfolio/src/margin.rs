use crate::position::Position;
use serde::{Deserialize, Serialize};

/// Calculated margin requirement for open positions.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MarginRequirement {
    pub initial_margin: f64,
    pub maintenance_margin: f64,
}

/// Margin calculation engine for options and derivatives.
#[derive(Debug, Clone)]
pub struct MarginCalculator {
    pub initial_margin_rate: f64,
    pub maintenance_margin_rate: f64,
}

impl Default for MarginCalculator {
    fn default() -> Self {
        Self {
            initial_margin_rate: 0.15,
            maintenance_margin_rate: 0.10,
        }
    }
}

impl MarginCalculator {
    pub fn new(initial_rate: f64, maintenance_rate: f64) -> Self {
        Self {
            initial_margin_rate: initial_rate,
            maintenance_margin_rate: maintenance_rate,
        }
    }

    pub fn calculate_for_position(
        &self,
        position: &Position,
        underlying_price: f64,
    ) -> MarginRequirement {
        let notional = position.quantity.abs() * underlying_price;
        MarginRequirement {
            initial_margin: notional * self.initial_margin_rate,
            maintenance_margin: notional * self.maintenance_margin_rate,
        }
    }

    pub fn calculate_portfolio_margin(
        &self,
        positions: &[Position],
        underlying_price: f64,
    ) -> MarginRequirement {
        let total_notional: f64 = positions
            .iter()
            .map(|p| p.quantity.abs() * underlying_price)
            .sum();
        MarginRequirement {
            initial_margin: total_notional * self.initial_margin_rate,
            maintenance_margin: total_notional * self.maintenance_margin_rate,
        }
    }
}
