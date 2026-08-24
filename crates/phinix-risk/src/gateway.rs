//! Risk gateway for order validation and risk enforcement.
//!
//! This module implements the risk gateway that validates all orders
//! against risk limits before they are submitted to the exchange.

use std::sync::Arc;
use tracing::{debug, warn, error};

use phixum_model::{
    InstrumentId, OrderRequest, OrderSide, OrderType, PortfolioGreeks,
    OptionGreekValues, CryptoOption,
};
use phixum_network::{InfallibleMutex, InfallibleRwLock, SharedGreeks};

use super::{CollateralResource, RiskLimits, RiskRejection, PositionTracker};

/// Risk gateway for validating orders against risk limits.
///
/// All orders must pass through this gateway before being submitted
/// to the exchange. The gateway enforces position limits, margin
/// requirements, and other risk controls.
#[derive(Debug)]
pub struct RiskGateway {
    /// Risk limits configuration
    limits: RiskLimits,
    
    /// Current position tracker
    position_tracker: InfallibleMutex<PositionTracker>,
    
    /// Shared portfolio Greeks snapshot
    shared_greeks: SharedGreeks,
    
    /// Collateral pool for margin management
    collateral_pool: InfallibleMutex<super::CollateralPool>,
}

impl RiskGateway {
    /// Create a new risk gateway.
    ///
    /// # Arguments
    /// * `limits` - Risk limits configuration
    /// * `shared_greeks` - Shared portfolio Greeks snapshot
    /// * `initial_collateral_usd` - Initial collateral amount in USD
    ///
    /// # Returns
    /// A new risk gateway instance
    pub fn new(
        limits: RiskLimits,
        shared_greeks: SharedGreeks,
        initial_collateral_usd: f64,
    ) -> Self {
        Self {
            limits,
            position_tracker: InfallibleMutex::new(PositionTracker::new()),
            shared_greeks,
            collateral_pool: InfallibleMutex::new(super::CollateralPool::new(initial_collateral_usd)),
        }
    }

    /// Validate an order against risk limits.
    ///
    /// This method performs comprehensive risk checks including:
    /// - Position limits (delta, vega, gamma, theta)
    /// - Notional limits
    /// - Collateral requirements
    /// - Open order limits
    ///
    /// # Arguments
    /// * `order` - The order request to validate
    /// * `collateral` - Collateral resource allocated for the order
    ///
    /// # Returns
    /// * `Ok(CollateralResource)` if order passes all checks
    /// * `Err(RiskRejection)` if order violates any risk limit
    pub fn validate_order(
        &self,
        order: &OrderRequest,
        collateral: CollateralResource,
    ) -> Result<CollateralResource, RiskRejection> {
        debug!("Validating order: {:?}", order);

        // 1. Check basic order validity
        self.validate_order_basic(order)?;

        // 2. Check notional limits
        self.validate_notional_limits(order)?;

        // 3. Check open order limits
        self.validate_open_order_limits(order)?;

        // 4. Check position limits
        self.validate_position_limits(order)?;

        // 5. Check collateral requirements
        let collateral = self.validate_collateral_requirements(order, collateral)?;

        // If all checks pass, increment open order count
        self.increment_open_order_count(&order.instrument_id);

        debug!("Order validation passed for: {:?}", order);
        Ok(collateral)
    }

    /// Release collateral when an order is filled or cancelled.
    ///
    /// # Arguments
    /// * `order` - The order being released
    /// * `collateral` - The collateral resource to return
    /// * `is_fill` - Whether the order was filled (true) or cancelled (false)
    pub fn release_collateral(
        &self,
        order: &OrderRequest,
        collateral: CollateralResource,
        is_fill: bool,
    ) {
        debug!(
            "Releasing collateral for order: {:?}, is_fill: {}",
            order, is_fill
        );

        // Decrement open order count
        self.decrement_open_order_count(&order.instrument_id);

        // Return collateral to pool
        let mut pool = self.collateral_pool.lock();
        pool.return_collateral(collateral);

        // If this was a fill, update position tracker
        if is_fill {
            self.update_position_on_fill(order);
        }
    }

    /// Get current available collateral.
    ///
    /// # Returns
    /// Available collateral amount in USD
    pub fn available_collateral(&self) -> f64 {
        let pool = self.collateral_pool.lock();
        pool.available()
    }

    /// Get current risk limits.
    ///
    /// # Returns
    /// Current risk limits configuration
    pub fn risk_limits(&self) -> &RiskLimits {
        &self.limits
    }

    /// Update risk limits.
    ///
    /// # Arguments
    /// * `new_limits` - New risk limits configuration
    pub fn update_risk_limits(&mut self, new_limits: RiskLimits) {
        warn!("Updating risk limits: {:?}", new_limits);
        self.limits = new_limits;
    }

    /// Add additional collateral to the pool.
    ///
    /// # Arguments
    /// * `amount` - Amount to add in USD
    ///
    /// # Returns
    /// * `Ok(())` if addition succeeds
    /// * `Err(RiskRejection)` if amount is invalid
    pub fn add_collateral(&self, amount: f64) -> Result<(), RiskRejection> {
        let mut pool = self.collateral_pool.lock();
        pool.add_collateral(amount).map_err(|e| match e {
            super::CollateralError::InvalidAmount { amount } => RiskRejection::InvalidOrder {
                reason: format!("Invalid collateral amount: {}", amount),
            },
            _ => RiskRejection::InvalidOrder {
                reason: "Collateral error".to_string(),
            },
        })
    }

    /// Get current position for an instrument.
    ///
    /// # Arguments
    /// * `instrument_id` - The instrument ID
    ///
    /// # Returns
    /// Current position size
    pub fn get_position(&self, instrument_id: &InstrumentId) -> f64 {
        let tracker = self.position_tracker.lock();
        tracker.get_position(instrument_id)
    }

    /// Get current Greeks for an underlying.
    ///
    /// # Arguments
    /// * `underlying` - The underlying symbol
    ///
    /// # Returns
    /// Current Greeks exposure
    pub fn get_greeks(&self, underlying: &str) -> OptionGreekValues {
        // First check if we have current Greeks in the shared snapshot
        let shared_greeks = self.shared_greeks.load();
        
        if shared_greeks.ts_event > 0 {
            // Extract Greeks for the specific underlying
            // Note: This is a simplified implementation
            // In practice, you'd need to track Greeks per underlying
            return shared_greeks.greeks;
        }

        // Fallback to position tracker
        let tracker = self.position_tracker.lock();
        tracker.get_greeks(underlying)
    }

    /// Validate basic order parameters.
    fn validate_order_basic(&self, order: &OrderRequest) -> Result<(), RiskRejection> {
        if order.quantity <= 0.0 {
            return Err(RiskRejection::InvalidOrder {
                reason: "Order quantity must be positive".to_string(),
            });
        }

        if let Some(price) = order.price {
            if price <= 0.0 {
                return Err(RiskRejection::InvalidOrder {
                    reason: "Order price must be positive".to_string(),
                });
            }
        }

        if order.order_type == OrderType::Limit && order.price.is_none() {
            return Err(RiskRejection::InvalidOrder {
                reason: "Limit orders must have a price".to_string(),
            });
        }

        Ok(())
    }

    /// Validate notional limits.
    fn validate_notional_limits(&self, order: &OrderRequest) -> Result<(), RiskRejection> {
        // Calculate order notional (simplified - in practice you'd need current market price)
        let price = order.price.unwrap_or(0.0); // This would be market price for market orders
        let notional = order.quantity * price;

        if notional > self.limits.max_notional_per_order {
            return Err(RiskRejection::NotionalLimitBreached {
                notional,
                limit: self.limits.max_notional_per_order,
            });
        }

        // Check total notional exposure
        let tracker = self.position_tracker.lock();
        let current_total = tracker.calculate_total_notional(&std::collections::HashMap::new());
        if current_total + notional > self.limits.max_total_notional {
            return Err(RiskRejection::TotalNotionalLimitBreached {
                current: current_total,
                limit: self.limits.max_total_notional,
            });
        }

        Ok(())
    }

    /// Validate open order limits.
    fn validate_open_order_limits(&self, order: &OrderRequest) -> Result<(), RiskRejection> {
        let tracker = self.position_tracker.lock();
        let current_count = tracker.get_open_order_count(&order.instrument_id);

        if current_count >= self.limits.max_open_orders_per_instrument {
            return Err(RiskRejection::TooManyOpenOrders {
                count: current_count,
                limit: self.limits.max_open_orders_per_instrument,
                instrument_id: order.instrument_id.clone(),
            });
        }

        Ok(())
    }

    /// Validate position limits.
    fn validate_position_limits(&self, order: &OrderRequest) -> Result<(), RiskRejection> {
        // Get current portfolio Greeks
        let shared_greeks = self.shared_greeks.load();
        let current_greeks = shared_greeks.as_ref();

        if current_greeks.ts_event > 0 {
            // Calculate the Greeks impact of this order
            // This is a simplified implementation - in practice you'd need
            // to calculate the exact Greeks of the order
            let order_greeks = self.estimate_order_greeks(order);

            // Check delta limits
            let new_delta = current_greeks.greeks.delta + order_greeks.delta;
            if new_delta.abs() > self.limits.max_delta("BTC") {
                return Err(RiskRejection::DeltaLimitBreached {
                    current: new_delta,
                    limit: self.limits.max_delta("BTC"),
                    underlying: "BTC".to_string(),
                });
            }

            // Check vega limits
            let new_vega = current_greeks.greeks.vega + order_greeks.vega;
            if new_vega.abs() > self.limits.max_vega("BTC") {
                return Err(RiskRejection::VegaLimitBreached {
                    current: new_vega,
                    limit: self.limits.max_vega("BTC"),
                    underlying: "BTC".to_string(),
                });
            }

            // Check gamma limits
            let new_gamma = current_greeks.greeks.gamma + order_greeks.gamma;
            if new_gamma.abs() > self.limits.max_gamma("BTC") {
                return Err(RiskRejection::GammaLimitBreached {
                    current: new_gamma,
                    limit: self.limits.max_gamma("BTC"),
                    underlying: "BTC".to_string(),
                });
            }

            // Check theta limits (remember theta is negative for decay)
            let new_theta = current_greeks.greeks.theta + order_greeks.theta;
            if new_theta < self.limits.max_theta("BTC") {
                return Err(RiskRejection::ThetaLimitBreached {
                    current: new_theta,
                    limit: self.limits.max_theta("BTC"),
                    underlying: "BTC".to_string(),
                });
            }
        }

        Ok(())
    }

    /// Validate collateral requirements.
    fn validate_collateral_requirements(
        &self,
        order: &OrderRequest,
        collateral: CollateralResource,
    ) -> Result<CollateralResource, RiskRejection> {
        let required = self.estimate_collateral_requirement(order);
        let available = collateral.amount();

        if available < required {
            return Err(RiskRejection::InsufficientCollateral {
                required,
                available,
            });
        }

        Ok(collateral)
    }

    /// Estimate the Greeks impact of an order.
    ///
    /// This is a simplified implementation. In practice, you'd need
    /// to calculate the exact Greeks using the pricing engine.
    fn estimate_order_greeks(&self, order: &OrderRequest) -> OptionGreekValues {
        // Simplified estimation - in practice this would use the pricing engine
        let multiplier = match order.side {
            OrderSide::Buy => 1.0,
            OrderSide::Sell => -1.0,
        };

        // Rough estimates based on order size
        let base_greeks = OptionGreekValues::new(
            0.01 * order.quantity,   // delta
            0.001 * order.quantity,  // gamma
            0.1 * order.quantity,    // vega
            -0.05 * order.quantity,  // theta
            0.02 * order.quantity,   // rho
        );

        base_greeks * multiplier
    }

    /// Estimate collateral requirement for an order.
    ///
    /// This is a simplified implementation. In practice, you'd need
    /// to calculate the exact margin requirement.
    fn estimate_collateral_requirement(&self, order: &OrderRequest) -> f64 {
        // Simplified: 20% of notional value as collateral
        let price = order.price.unwrap_or(50000.0); // Default price estimation
        let notional = order.quantity * price;
        notional * 0.2
    }

    /// Update position tracker on order fill.
    fn update_position_on_fill(&self, order: &OrderRequest) {
        let mut tracker = self.position_tracker.lock();
        let quantity_change = match order.side {
            OrderSide::Buy => order.quantity,
            OrderSide::Sell => -order.quantity,
        };
        tracker.update_position(order.instrument_id.clone(), quantity_change);

        // Update Greeks (simplified)
        let greeks_change = self.estimate_order_greeks(order);
        tracker.update_greeks("BTC".to_string(), greeks_change);
    }

    /// Increment open order count.
    fn increment_open_order_count(&self, instrument_id: &InstrumentId) {
        let mut tracker = self.position_tracker.lock();
        tracker.increment_open_orders(instrument_id);
    }

    /// Decrement open order count.
    fn decrement_open_order_count(&self, instrument_id: &InstrumentId) {
        let mut tracker = self.position_tracker.lock();
        tracker.decrement_open_orders(instrument_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phixum_model::OptionGreekValues;
    use arc_swap::ArcSwap;

    fn create_test_order() -> OrderRequest {
        OrderRequest {
            instrument_id: "BTC-25DEC24-50000-C".into(),
            side: OrderSide::Buy,
            order_type: OrderType::Limit,
            quantity: 1.0,
            price: Some(1000.0),
            priority: 10,
        }
    }

    #[test]
    fn test_risk_gateway_creation() {
        let limits = RiskLimits::default();
        let shared_greeks = ArcSwap::from_pointee(PortfolioGreeks {
            greeks: OptionGreekValues::default(),
            pnl: 0.0,
            ts_event: 0,
        });
        
        let gateway = RiskGateway::new(limits, shared_greeks, 50000.0);
        
        assert_eq!(gateway.available_collateral(), 50000.0);
    }

    #[test]
    fn test_order_validation_basic() {
        let limits = RiskLimits::default();
        let shared_greeks = ArcSwap::from_pointee(PortfolioGreeks {
            greeks: OptionGreekValues::default(),
            pnl: 0.0,
            ts_event: 0,
        });
        
        let gateway = RiskGateway::new(limits, shared_greeks, 50000.0);
        
        // Valid order
        let order = create_test_order();
        let collateral = CollateralResource::new(1000.0).unwrap();
        let result = gateway.validate_order(&order, collateral);
        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_order_quantity() {
        let limits = RiskLimits::default();
        let shared_greeks = ArcSwap::from_pointee(PortfolioGreeks {
            greeks: OptionGreekValues::default(),
            pnl: 0.0,
            ts_event: 0,
        });
        
        let gateway = RiskGateway::new(limits, shared_greeks, 50000.0);
        
        let mut order = create_test_order();
        order.quantity = -1.0;
        
        let collateral = CollateralResource::new(1000.0).unwrap();
        let result = gateway.validate_order(&order, collateral);
        assert!(matches!(result, Err(RiskRejection::InvalidOrder { .. })));
    }

    #[test]
    fn test_notional_limit_breach() {
        let mut limits = RiskLimits::default();
        limits.max_notional_per_order = 500.0;  // Lower than order notional
        
        let shared_greeks = ArcSwap::from_pointee(PortfolioGreeks {
            greeks: OptionGreekValues::default(),
            pnl: 0.0,
            ts_event: 0,
        });
        
        let gateway = RiskGateway::new(limits, shared_greeks, 50000.0);
        
        let order = create_test_order();  // Notional = 1000.0
        let collateral = CollateralResource::new(1000.0).unwrap();
        let result = gateway.validate_order(&order, collateral);
        assert!(matches!(result, Err(RiskRejection::NotionalLimitBreached { .. })));
    }

    #[test]
    fn test_collateral_release() {
        let limits = RiskLimits::default();
        let shared_greeks = ArcSwap::from_pointee(PortfolioGreeks {
            greeks: OptionGreekValues::default(),
            pnl: 0.0,
            ts_event: 0,
        });
        
        let gateway = RiskGateway::new(limits, shared_greeks, 50000.0);
        
        let order = create_test_order();
        let collateral = CollateralResource::new(1000.0).unwrap();
        
        // Release on cancel
        gateway.release_collateral(&order, collateral, false);
        assert_eq!(gateway.available_collateral(), 51000.0);  // Should be returned
    }
}
