use serde::{Deserialize, Serialize};

/// Standard currency / asset symbol representation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Currency(String);

impl Currency {
    pub fn new(code: impl Into<String>) -> Self {
        Self(code.into().to_uppercase())
    }

    pub fn code(&self) -> &str {
        &self.0
    }

    pub fn usd() -> Self {
        Self::new("USD")
    }

    pub fn btc() -> Self {
        Self::new("BTC")
    }

    pub fn eth() -> Self {
        Self::new("ETH")
    }
}

/// Fixed or floating currency cash balance.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Money {
    pub amount: f64,
}

impl Money {
    pub const fn new(amount: f64) -> Self {
        Self { amount }
    }

    pub const fn zero() -> Self {
        Self { amount: 0.0 }
    }

    pub fn is_positive(&self) -> bool {
        self.amount > 0.0
    }
}
