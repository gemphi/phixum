//! Forward-mode automatic differentiation using Dual Numbers.
//!
//! Represents a value paired with its derivative: `Dual { val, der }`.
//! Supports basic arithmetic, power, exponential, natural log, and standard normal CDF.

use std::ops::{Add, Div, Mul, Neg, Sub};

/// Dual number for forward-mode automatic differentiation.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Dual {
    pub val: f64,
    pub der: f64,
}

impl Dual {
    /// Creates a constant value with zero derivative.
    pub const fn constant(val: f64) -> Self {
        Self { val, der: 0.0 }
    }

    /// Creates an independent variable with unit derivative.
    pub const fn variable(val: f64) -> Self {
        Self { val, der: 1.0 }
    }

    pub fn ln(self) -> Self {
        Self {
            val: self.val.ln(),
            der: self.der / self.val,
        }
    }

    pub fn exp(self) -> Self {
        let e = self.val.exp();
        Self {
            val: e,
            der: self.der * e,
        }
    }

    pub fn sqrt(self) -> Self {
        let s = self.val.sqrt();
        Self {
            val: s,
            der: self.der / (2.0 * s),
        }
    }

    pub fn powf(self, n: f64) -> Self {
        Self {
            val: self.val.powf(n),
            der: self.der * n * self.val.powf(n - 1.0),
        }
    }

    /// Standard Normal Cumulative Distribution Function (CDF) for dual numbers.
    pub fn norm_cdf(self) -> Self {
        let pdf = (-0.5 * self.val * self.val).exp() / std::f64::consts::SQRT_2 / (std::f64::consts::PI).sqrt();
        // Rational approximation for standard normal cdf
        let val = 0.5 * (1.0 + statrs_erf(self.val / std::f64::consts::SQRT_2));
        Self {
            val,
            der: self.der * pdf,
        }
    }
}

fn statrs_erf(x: f64) -> f64 {
    // Standard numerical erf approximation (Chebyshev)
    let a1 = 0.254829592;
    let a2 = -0.284496736;
    let a3 = 1.421413741;
    let a4 = -1.453152027;
    let a5 = 1.061405429;
    let p = 0.3275911;

    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let abs_x = x.abs();

    let t = 1.0 / (1.0 + p * abs_x);
    let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-abs_x * abs_x).exp();

    sign * y
}

impl Add for Dual {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            val: self.val + rhs.val,
            der: self.der + rhs.der,
        }
    }
}

impl Sub for Dual {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            val: self.val - rhs.val,
            der: self.der - rhs.der,
        }
    }
}

impl Mul for Dual {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self {
            val: self.val * rhs.val,
            der: self.val * rhs.der + self.der * rhs.val,
        }
    }
}

impl Div for Dual {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        Self {
            val: self.val / rhs.val,
            der: (self.der * rhs.val - self.val * rhs.der) / (rhs.val * rhs.val),
        }
    }
}

impl Neg for Dual {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            val: -self.val,
            der: -self.der,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_autodiff_basic() {
        // f(x) = x^2 + 3x + 5 at x = 2 => f(2) = 15, f'(2) = 2(2)+3 = 7
        let x = Dual::variable(2.0);
        let f = x * x + Dual::constant(3.0) * x + Dual::constant(5.0);
        assert_eq!(f.val, 15.0);
        assert_eq!(f.der, 7.0);
    }
}
