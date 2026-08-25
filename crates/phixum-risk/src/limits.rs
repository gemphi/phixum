//! Risk limits and rejection types.
//!
//! This module defines the risk limits that the system enforces and the
//! rejection types that are returned when limits are breached.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use phixum_model::{InstrumentId, OrderRequest, OrderSide};

/// Risk limits configuration.
///
/// These limits enforce position sizing and risk management rules to
/// prevent excessive exposure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskLimits {
    /// Maximum net delta per underlying (BTC)
    pub max_net_delta_btc: f64,

    /// Maximum net delta per underlying (ETH)
    pub max_net_delta_eth: f64,

    /// Maximum net vega per underlying (BTC)
    pub max_net_vega_btc: f64,

    /// Maximum net vega per underlying (ETH)
    pub max_net_vega_eth: f64,

    /// Maximum notional value per order in USD
    pub max_notional_per_order: f64,

    /// Maximum number of open orders per instrument
    pub max_open_orders_per_instrument: usize,

    /// Maximum total notional exposure across all positions
    pub max_total_notional: f64,

    /// Maximum gamma exposure per underlying
    pub max_gamma_btc: f64,

    /// Maximum gamma exposure per underlying
    pub max_gamma_eth: f64,

    /// Maximum theta exposure per underlying (negative values represent decay)
    pub max_theta_btc: f64,

    /// Maximum theta exposure per underlying (negative values represent decay)
    pub max_theta_eth: f64,
}

impl Default for RiskLimits {
    fn default() -> Self {
        Self {
            max_net_delta_btc: 1.0,
            max_net_delta_eth: 2.0,
            max_net_vega_btc: 100.0,
            max_net_vega_eth: 200.0,
            max_notional_per_order: 100000.0,
            max_open_orders_per_instrument: 2,
            max_total_notional: 1000000.0,
            max_gamma_btc: 50.0,
            max_gamma_eth: 100.0,
            max_theta_btc: -1000.0, // Negative because theta is decay
            max_theta_eth: -2000.0, // Negative because theta is decay
        }
    }
}

impl RiskLimits {
    /// Create new risk limits with the specified values.
    pub fn new(
        max_net_delta_btc: f64,
        max_net_delta_eth: f64,
        max_net_vega_btc: f64,
        max_net_vega_eth: f64,
        max_notional_per_order: f64,
        max_open_orders_per_instrument: usize,
    ) -> Self {
        Self {
            max_net_delta_btc,
            max_net_delta_eth,
            max_net_vega_btc,
            max_net_vega_eth,
            max_notional_per_order,
            max_open_orders_per_instrument,
            max_total_notional: 1000000.0,
            max_gamma_btc: 50.0,
            max_gamma_eth: 100.0,
            max_theta_btc: -1000.0,
            max_theta_eth: -2000.0,
        }
    }

    /// Get the maximum delta for the given underlying.
    pub fn max_delta(&self, underlying: &str) -> f64 {
        match underlying.to_uppercase().as_str() {
            "BTC" => self.max_net_delta_btc,
            "ETH" => self.max_net_delta_eth,
            _ => 0.0, // Conservative default for unknown underlyings
        }
    }

    /// Get the maximum vega for the given underlying.
    pub fn max_vega(&self, underlying: &str) -> f64 {
        match underlying.to_uppercase().as_str() {
            "BTC" => self.max_net_vega_btc,
            "ETH" => self.max_net_vega_eth,
            _ => 0.0, // Conservative default for unknown underlyings
        }
    }

    /// Get the maximum gamma for the given underlying.
    pub fn max_gamma(&self, underlying: &str) -> f64 {
        match underlying.to_uppercase().as_str() {
            "BTC" => self.max_gamma_btc,
            "ETH" => self.max_gamma_eth,
            _ => 0.0, // Conservative default for unknown underlyings
        }
    }

    /// Get the maximum theta for the given underlying.
    pub fn max_theta(&self, underlying: &str) -> f64 {
        match underlying.to_uppercase().as_str() {
            "BTC" => self.max_theta_btc,
            "ETH" => self.max_theta_eth,
            _ => 0.0, // Conservative default for unknown underlyings
        }
    }
}

/// Risk rejection reasons.
///
/// These are returned when an order violates risk limits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RiskRejection {
    /// Delta limit would be breached
    DeltaLimitBreached {
        /// Current delta exposure
        current: f64,
        /// Delta limit
        limit: f64,
        /// Underlying symbol
        underlying: String,
    },

    /// Vega limit would be breached
    VegaLimitBreached {
        /// Current vega exposure
        current: f64,
        /// Vega limit
        limit: f64,
        /// Underlying symbol
        underlying: String,
    },

    /// Gamma limit would be breached
    GammaLimitBreached {
        /// Current gamma exposure
        current: f64,
        /// Gamma limit
        limit: f64,
        /// Underlying symbol
        underlying: String,
    },

    /// Theta limit would be breached
    ThetaLimitBreached {
        /// Current theta exposure
        current: f64,
        /// Theta limit
        limit: f64,
        /// Underlying symbol
        underlying: String,
    },

    /// Notional value limit would be breached
    NotionalLimitBreached {
        /// Order notional value
        notional: f64,
        /// Notional limit
        limit: f64,
    },

    /// Total notional exposure limit would be breached
    TotalNotionalLimitBreached {
        /// Current total notional
        current: f64,
        /// Total notional limit
        limit: f64,
    },

    /// Insufficient collateral for the order
    InsufficientCollateral {
        /// Required collateral
        required: f64,
        /// Available collateral
        available: f64,
    },

    /// Too many open orders for the instrument
    TooManyOpenOrders {
        /// Current open order count
        count: usize,
        /// Maximum allowed
        limit: usize,
        /// Instrument ID
        instrument_id: InstrumentId,
    },

    /// Invalid order parameters
    InvalidOrder {
        /// Reason for invalidity
        reason: String,
    },
}

impl std::fmt::Display for RiskRejection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RiskRejection::DeltaLimitBreached {
                current,
                limit,
                underlying,
            } => {
                write!(
                    f,
                    "Delta limit breached for {}: {} > {}",
                    underlying, current, limit
                )
            }
            RiskRejection::VegaLimitBreached {
                current,
                limit,
                underlying,
            } => {
                write!(
                    f,
                    "Vega limit breached for {}: {} > {}",
                    underlying, current, limit
                )
            }
            RiskRejection::GammaLimitBreached {
                current,
                limit,
                underlying,
            } => {
                write!(
                    f,
                    "Gamma limit breached for {}: {} > {}",
                    underlying, current, limit
                )
            }
            RiskRejection::ThetaLimitBreached {
                current,
                limit,
                underlying,
            } => {
                write!(
                    f,
                    "Theta limit breached for {}: {} < {}",
                    underlying, current, limit
                )
            }
            RiskRejection::NotionalLimitBreached { notional, limit } => {
                write!(
                    f,
                    "Notional limit breached: ${:.2} > ${:.2}",
                    notional, limit
                )
            }
            RiskRejection::TotalNotionalLimitBreached { current, limit } => {
                write!(
                    f,
                    "Total notional limit breached: ${:.2} > ${:.2}",
                    current, limit
                )
            }
            RiskRejection::InsufficientCollateral {
                required,
                available,
            } => {
                write!(
                    f,
                    "Insufficient collateral: required ${:.2}, available ${:.2}",
                    required, available
                )
            }
            RiskRejection::TooManyOpenOrders {
                count,
                limit,
                instrument_id,
            } => {
                write!(
                    f,
                    "Too many open orders for {}: {} > {}",
                    instrument_id, count, limit
                )
            }
            RiskRejection::InvalidOrder { reason } => {
                write!(f, "Invalid order: {}", reason)
            }
        }
    }
}

impl std::error::Error for RiskRejection {}

/// Position tracker for monitoring risk limits.
///
/// This tracks current positions and calculates exposure metrics.
#[derive(Debug, Clone)]
pub struct PositionTracker {
    /// Current positions by instrument
    positions: HashMap<InstrumentId, f64>,
    /// Current Greeks by underlying
    greeks_by_underlying: HashMap<String, phixum_model::OptionGreekValues>,
    /// Open order counts by instrument
    open_order_counts: HashMap<InstrumentId, usize>,
}

impl PositionTracker {
    /// Create a new position tracker.
    pub fn new() -> Self {
        Self {
            positions: HashMap::new(),
            greeks_by_underlying: HashMap::new(),
            open_order_counts: HashMap::new(),
        }
    }

    /// Update a position.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    /// * `quantity_change` - Change in position (positive for long, negative for short)
    pub fn update_position(&mut self, instrument_id: InstrumentId, quantity_change: f64) {
        let current = self.positions.entry(instrument_id.clone()).or_insert(0.0);
        *current += quantity_change;

        // Remove zero positions to keep the map clean
        if *current == 0.0 {
            self.positions.remove(&instrument_id);
        }
    }

    /// Update Greeks for an underlying.
    ///
    /// # Arguments
    /// * `underlying` - The underlying symbol
    /// * `greeks_change` - Change in Greeks
    pub fn update_greeks(
        &mut self,
        underlying: String,
        greeks_change: phixum_model::OptionGreekValues,
    ) {
        let current = self
            .greeks_by_underlying
            .entry(underlying.clone())
            .or_insert_with(phixum_model::OptionGreekValues::default);
        *current = *current + greeks_change;

        // Remove zero Greeks to keep the map clean
        if current.delta == 0.0
            && current.gamma == 0.0
            && current.vega == 0.0
            && current.theta == 0.0
            && current.rho == 0.0
        {
            self.greeks_by_underlying.remove(&underlying);
        }
    }

    /// Increment open order count for an instrument.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    pub fn increment_open_orders(&mut self, instrument_id: &InstrumentId) {
        let count = self
            .open_order_counts
            .entry(instrument_id.clone())
            .or_insert(0);
        *count += 1;
    }

    /// Decrement open order count for an instrument.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    pub fn decrement_open_orders(&mut self, instrument_id: &InstrumentId) {
        if let Some(count) = self.open_order_counts.get_mut(instrument_id) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.open_order_counts.remove(instrument_id);
            }
        }
    }

    /// Get current position for an instrument.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    ///
    /// # Returns
    /// Current position (0.0 if no position)
    pub fn get_position(&self, instrument_id: &InstrumentId) -> f64 {
        self.positions.get(instrument_id).copied().unwrap_or(0.0)
    }

    /// Get current Greeks for an underlying.
    ///
    /// # Arguments
    /// * `underlying` - The underlying symbol
    ///
    /// # Returns
    /// Current Greeks (zero values if no exposure)
    pub fn get_greeks(&self, underlying: &str) -> phixum_model::OptionGreekValues {
        self.greeks_by_underlying
            .get(underlying)
            .copied()
            .unwrap_or_default()
    }

    /// Get open order count for an instrument.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    ///
    /// # Returns
    /// Current open order count
    pub fn get_open_order_count(&self, instrument_id: &InstrumentId) -> usize {
        self.open_order_counts
            .get(instrument_id)
            .copied()
            .unwrap_or(0)
    }

    /// Calculate total notional exposure.
    ///
    /// # Arguments
    /// * `prices` - Current prices for instruments
    ///
    /// # Returns
    /// Total notional exposure
    pub fn calculate_total_notional(&self, prices: &HashMap<InstrumentId, f64>) -> f64 {
        self.positions
            .iter()
            .map(|(instrument_id, position)| {
                let price = prices.get(instrument_id).copied().unwrap_or(0.0);
                position.abs() * price
            })
            .sum()
    }
}

impl Default for PositionTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phixum_model::OptionGreekValues;

    #[test]
    fn test_risk_limits_default() {
        let limits = RiskLimits::default();
        assert_eq!(limits.max_net_delta_btc, 1.0);
        assert_eq!(limits.max_net_delta_eth, 2.0);
        assert_eq!(limits.max_notional_per_order, 100000.0);
    }

    #[test]
    fn test_risk_limits_getters() {
        let limits = RiskLimits::default();
        assert_eq!(limits.max_delta("BTC"), 1.0);
        assert_eq!(limits.max_delta("ETH"), 2.0);
        assert_eq!(limits.max_delta("UNKNOWN"), 0.0);
    }

    #[test]
    fn test_risk_rejection_display() {
        let rejection = RiskRejection::DeltaLimitBreached {
            current: 1.5,
            limit: 1.0,
            underlying: "BTC".to_string(),
        };
        assert_eq!(
            rejection.to_string(),
            "Delta limit breached for BTC: 1.5 > 1"
        );
    }

    #[test]
    fn test_position_tracker() {
        let mut tracker = PositionTracker::new();
        let instrument_id: InstrumentId = "BTC-25DEC24-50000-C".into();

        // Update position
        tracker.update_position(instrument_id.clone(), 10.0);
        assert_eq!(tracker.get_position(&instrument_id), 10.0);

        // Update Greeks
        let greeks = OptionGreekValues::new(0.5, 0.1, 20.0, -5.0, 10.0);
        tracker.update_greeks("BTC".to_string(), greeks);

        let btc_greeks = tracker.get_greeks("BTC");
        assert_eq!(btc_greeks.delta, 0.5);
        assert_eq!(btc_greeks.vega, 20.0);

        // Open orders
        tracker.increment_open_orders(&instrument_id);
        assert_eq!(tracker.get_open_order_count(&instrument_id), 1);

        tracker.decrement_open_orders(&instrument_id);
        assert_eq!(tracker.get_open_order_count(&instrument_id), 0);
    }

    #[test]
    fn test_position_tracker_zero_cleanup() {
        let mut tracker = PositionTracker::new();
        let instrument_id: InstrumentId = "BTC-25DEC24-50000-C".into();

        // Add and remove position
        tracker.update_position(instrument_id.clone(), 10.0);
        tracker.update_position(instrument_id.clone(), -10.0);
        assert_eq!(tracker.get_position(&instrument_id), 0.0);

        // Add and remove Greeks
        let greeks = OptionGreekValues::new(0.5, 0.1, 20.0, -5.0, 10.0);
        tracker.update_greeks("BTC".to_string(), greeks);
        let negative_greeks = OptionGreekValues::new(-0.5, -0.1, -20.0, 5.0, -10.0);
        tracker.update_greeks("BTC".to_string(), negative_greeks);

        let btc_greeks = tracker.get_greeks("BTC");
        assert_eq!(btc_greeks.delta, 0.0);
        assert_eq!(btc_greeks.vega, 0.0);
    }
}
