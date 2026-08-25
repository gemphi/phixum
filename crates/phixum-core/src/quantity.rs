use serde::{Deserialize, Serialize};

/// High-precision price representation with scaling precision.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Price {
    raw: f64,
    precision: u8,
}

impl Price {
    pub const fn from_f64(raw: f64, precision: u8) -> Self {
        Self { raw, precision }
    }

    pub const fn as_f64(&self) -> f64 {
        self.raw
    }

    pub const fn precision(&self) -> u8 {
        self.precision
    }

    pub fn multiply_qty(&self, qty: Quantity) -> Price {
        Price::from_f64(self.raw * qty.as_f64(), self.precision)
    }
}

/// High-precision quantity representation with scaling precision.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Quantity {
    raw: f64,
    precision: u8,
}

impl Quantity {
    pub const fn from_f64(raw: f64, precision: u8) -> Self {
        Self { raw, precision }
    }

    pub const fn as_f64(&self) -> f64 {
        self.raw
    }

    pub const fn precision(&self) -> u8 {
        self.precision
    }

    pub const fn zero(precision: u8) -> Self {
        Self {
            raw: 0.0,
            precision,
        }
    }
}
