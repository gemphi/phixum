//! High-order and cross-derivative Greek tensor values.
//!
//! Provides exact second-order and cross-order sensitivities:
//! - Vanna: d(Delta)/d(Vol) = d(Vega)/d(Spot)
//! - Volga (Vomma): d(Vega)/d(Vol) = d^2(Price)/d(Vol)^2
//! - Charm (Delta decay): -d(Delta)/d(Time)
//! - Color (Gamma decay): -d(Gamma)/d(Time)
//! - Speed: d(Gamma)/d(Spot) = d^3(Price)/d(Spot)^3

use serde::{Deserialize, Serialize};
use std::ops::{Add, Mul};

/// Tensor of first, second, and cross-order Greeks.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct TensorGreeks {
    // Primary first-order
    pub delta: f64,
    pub vega: f64,
    pub theta: f64,
    pub rho: f64,
    
    // Primary second-order
    pub gamma: f64,
    pub volga: f64,
    pub vanna: f64,
    pub charm: f64,
    
    // Third-order / higher-order
    pub speed: f64,
    pub color: f64,
}

impl TensorGreeks {
    pub const fn zero() -> Self {
        Self {
            delta: 0.0,
            vega: 0.0,
            theta: 0.0,
            rho: 0.0,
            gamma: 0.0,
            volga: 0.0,
            vanna: 0.0,
            charm: 0.0,
            speed: 0.0,
            color: 0.0,
        }
    }

    /// Linear scalar scaling for portfolio aggregation without heap allocation.
    pub fn scale(self, factor: f64) -> Self {
        Self {
            delta: self.delta * factor,
            vega: self.vega * factor,
            theta: self.theta * factor,
            rho: self.rho * factor,
            gamma: self.gamma * factor,
            volga: self.volga * factor,
            vanna: self.vanna * factor,
            charm: self.charm * factor,
            speed: self.speed * factor,
            color: self.color * factor,
        }
    }
}

impl Add for TensorGreeks {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            delta: self.delta + rhs.delta,
            vega: self.vega + rhs.vega,
            theta: self.theta + rhs.theta,
            rho: self.rho + rhs.rho,
            gamma: self.gamma + rhs.gamma,
            volga: self.volga + rhs.volga,
            vanna: self.vanna + rhs.vanna,
            charm: self.charm + rhs.charm,
            speed: self.speed + rhs.speed,
            color: self.color + rhs.color,
        }
    }
}

impl Mul<f64> for TensorGreeks {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        self.scale(rhs)
    }
}
