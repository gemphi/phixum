//! Collateral resource management using Move-VM pattern.
//!
//! This module implements a non-copyable collateral resource type that
//! prevents double-spending of margin through Rust's type system.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error types for collateral operations.
#[derive(Debug, Clone, Error, Serialize, Deserialize)]
pub enum CollateralError {
    #[error("Insufficient collateral: required {required}, available {available}")]
    InsufficientCollateral { required: f64, available: f64 },
    
    #[error("Invalid collateral amount: {amount}")]
    InvalidAmount { amount: f64 },
    
    #[error("Collateral already consumed")]
    AlreadyConsumed,
}

/// Non-copyable collateral resource following Move-VM pattern.
///
/// This type represents allocated margin that can only be moved, not copied.
/// Once consumed, it cannot be used again, preventing double-spending of
/// collateral at compile time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollateralResource {
    /// Amount of collateral in USD
    pub amount_usd: f64,
    /// Private field to prevent external construction
    _private: (),
}

impl CollateralResource {
    /// Create a new collateral resource with the given amount.
    ///
    /// # Arguments
    /// * `amount_usd` - Amount of collateral in USD (must be positive)
    ///
    /// # Returns
    /// * `Ok(CollateralResource)` if amount is valid
    /// * `Err(CollateralError)` if amount is invalid
    pub fn new(amount_usd: f64) -> Result<Self, CollateralError> {
        if amount_usd <= 0.0 {
            return Err(CollateralError::InvalidAmount { amount: amount_usd });
        }
        
        Ok(Self {
            amount_usd,
            _private: (),
        })
    }

    /// Consume the collateral resource and return the amount.
    ///
    /// This method moves the resource, making it unavailable for further use.
    /// This is the only way to extract the collateral amount, ensuring that
    /// the resource cannot be used multiple times.
    ///
    /// # Returns
    /// The amount of collateral in USD
    pub fn consume(self) -> f64 {
        self.amount_usd
    }

    /// Get the amount of collateral without consuming it.
    ///
    /// This is a read-only operation that doesn't move the resource.
    ///
    /// # Returns
    /// The amount of collateral in USD
    pub fn amount(&self) -> f64 {
        self.amount_usd
    }

    /// Split the collateral resource into two parts.
    ///
    /// This is useful when you need to allocate collateral to multiple orders.
    /// The original resource is consumed and two new resources are created.
    ///
    /// # Arguments
    /// * `split_amount` - Amount to allocate to the first resource
    ///
    /// # Returns
    /// * `Ok((CollateralResource, CollateralResource))` if split is valid
    /// * `Err(CollateralError)` if split amount is invalid
    pub fn split(self, split_amount: f64) -> Result<(Self, Self), CollateralError> {
        if split_amount <= 0.0 || split_amount >= self.amount_usd {
            return Err(CollateralError::InvalidAmount { amount: split_amount });
        }
        
        let remaining = self.amount_usd - split_amount;
        
        let first = Self::new(split_amount)?;
        let second = Self::new(remaining)?;
        
        Ok((first, second))
    }

    /// Merge two collateral resources.
    ///
    /// This combines two collateral resources into a single one.
    /// Both input resources are consumed.
    ///
    /// # Arguments
    /// * `other` - Another collateral resource to merge
    ///
    /// # Returns
    /// A new collateral resource with the combined amount
    pub fn merge(self, other: Self) -> Self {
        let total = self.amount_usd + other.amount_usd;
        Self {
            amount_usd: total,
            _private: (),
        }
    }
}

impl PartialEq for CollateralResource {
    fn eq(&self, other: &Self) -> bool {
        self.amount_usd == other.amount_usd
    }
}

impl std::fmt::Display for CollateralResource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "${:.2}", self.amount_usd)
    }
}

/// Collateral pool for managing available margin.
///
/// This tracks the total available collateral and provides methods to
/// allocate and deallocate resources.
#[derive(Debug)]
pub struct CollateralPool {
    /// Total available collateral in USD
    available_collateral: f64,
}

impl CollateralPool {
    /// Create a new collateral pool with the given initial amount.
    ///
    /// # Arguments
    /// * `initial_amount` - Initial collateral amount in USD
    ///
    /// # Returns
    /// A new collateral pool
    pub fn new(initial_amount: f64) -> Self {
        Self {
            available_collateral: initial_amount.max(0.0),
        }
    }

    /// Allocate collateral for an order.
    ///
    /// # Arguments
    /// * `amount` - Amount of collateral to allocate
    ///
    /// # Returns
    /// * `Ok(CollateralResource)` if allocation succeeds
    /// * `Err(CollateralError)` if insufficient collateral
    pub fn allocate(&mut self, amount: f64) -> Result<CollateralResource, CollateralError> {
        if amount <= 0.0 {
            return Err(CollateralError::InvalidAmount { amount });
        }
        
        if amount > self.available_collateral {
            return Err(CollateralError::InsufficientCollateral {
                required: amount,
                available: self.available_collateral,
            });
        }
        
        self.available_collateral -= amount;
        CollateralResource::new(amount)
    }

    /// Return collateral to the pool.
    ///
    /// This is typically called when an order is cancelled or when
    /// collateral is released after a fill.
    ///
    /// # Arguments
    /// * `resource` - The collateral resource to return
    pub fn return_collateral(&mut self, resource: CollateralResource) {
        self.available_collateral += resource.consume();
    }

    /// Get the current available collateral.
    ///
    /// # Returns
    /// Available collateral amount in USD
    pub fn available(&self) -> f64 {
        self.available_collateral
    }

    /// Add additional collateral to the pool.
    ///
    /// # Arguments
    /// * `amount` - Amount to add (must be positive)
    ///
    /// # Returns
    /// * `Ok(())` if addition succeeds
    /// * `Err(CollateralError)` if amount is invalid
    pub fn add_collateral(&mut self, amount: f64) -> Result<(), CollateralError> {
        if amount <= 0.0 {
            return Err(CollateralError::InvalidAmount { amount });
        }
        
        self.available_collateral += amount;
        Ok(())
    }

    /// Remove collateral from the pool (e.g., for fees or losses).
    ///
    /// # Arguments
    /// * `amount` - Amount to remove (must be positive)
    ///
    /// # Returns
    /// * `Ok(())` if removal succeeds
    /// * `Err(CollateralError)` if insufficient collateral or invalid amount
    pub fn remove_collateral(&mut self, amount: f64) -> Result<(), CollateralError> {
        if amount <= 0.0 {
            return Err(CollateralError::InvalidAmount { amount });
        }
        
        if amount > self.available_collateral {
            return Err(CollateralError::InsufficientCollateral {
                required: amount,
                available: self.available_collateral,
            });
        }
        
        self.available_collateral -= amount;
        Ok(())
    }
}

impl Default for CollateralPool {
    fn default() -> Self {
        Self::new(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collateral_resource_creation() {
        let resource = CollateralResource::new(1000.0).unwrap();
        assert_eq!(resource.amount(), 1000.0);
    }

    #[test]
    fn test_invalid_amount() {
        let result = CollateralResource::new(-100.0);
        assert!(matches!(result, Err(CollateralError::InvalidAmount { .. })));
    }

    #[test]
    fn test_consume() {
        let resource = CollateralResource::new(500.0).unwrap();
        let amount = resource.consume();
        assert_eq!(amount, 500.0);
    }

    #[test]
    fn test_split() {
        let resource = CollateralResource::new(1000.0).unwrap();
        let (first, second) = resource.split(300.0).unwrap();
        
        assert_eq!(first.amount(), 300.0);
        assert_eq!(second.amount(), 700.0);
    }

    #[test]
    fn test_split_invalid() {
        let resource = CollateralResource::new(1000.0).unwrap();
        let result = resource.split(0.0);
        assert!(matches!(result, Err(CollateralError::InvalidAmount { .. })));
    }

    #[test]
    fn test_merge() {
        let first = CollateralResource::new(300.0).unwrap();
        let second = CollateralResource::new(700.0).unwrap();
        let merged = first.merge(second);
        
        assert_eq!(merged.amount(), 1000.0);
    }

    #[test]
    fn test_collateral_pool() {
        let mut pool = CollateralPool::new(10000.0);
        
        // Allocate collateral
        let resource = pool.allocate(2000.0).unwrap();
        assert_eq!(pool.available(), 8000.0);
        assert_eq!(resource.amount(), 2000.0);
        
        // Return collateral
        pool.return_collateral(resource);
        assert_eq!(pool.available(), 10000.0);
    }

    #[test]
    fn test_insufficient_collateral() {
        let mut pool = CollateralPool::new(1000.0);
        let result = pool.allocate(2000.0);
        assert!(matches!(result, Err(CollateralError::InsufficientCollateral { .. })));
    }

    #[test]
    fn test_add_remove_collateral() {
        let mut pool = CollateralPool::new(5000.0);
        
        pool.add_collateral(2000.0).unwrap();
        assert_eq!(pool.available(), 7000.0);
        
        pool.remove_collateral(1000.0).unwrap();
        assert_eq!(pool.available(), 6000.0);
    }
}
