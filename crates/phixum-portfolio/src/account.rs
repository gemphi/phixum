use phixum_core::Currency;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Cash balance state for an account currency.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AccountBalance {
    pub total: f64,
    pub locked: f64,
}

impl AccountBalance {
    pub fn available(&self) -> f64 {
        (self.total - self.locked).max(0.0)
    }
}

/// Multi-currency trading account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    balances: HashMap<Currency, AccountBalance>,
}

impl Account {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            balances: HashMap::new(),
        }
    }

    pub fn deposit(&mut self, currency: Currency, amount: f64) {
        let bal = self.balances.entry(currency).or_insert(AccountBalance {
            total: 0.0,
            locked: 0.0,
        });
        bal.total += amount;
    }

    pub fn withdraw(&mut self, currency: &Currency, amount: f64) -> Result<(), String> {
        let bal = self
            .balances
            .get_mut(currency)
            .ok_or("Currency balance not found")?;
        if bal.available() < amount {
            return Err("Insufficient available funds".to_string());
        }
        bal.total -= amount;
        Ok(())
    }

    pub fn get_balance(&self, currency: &Currency) -> f64 {
        self.balances.get(currency).map(|b| b.total).unwrap_or(0.0)
    }

    pub fn lock(&mut self, currency: &Currency, amount: f64) -> Result<(), String> {
        let bal = self
            .balances
            .get_mut(currency)
            .ok_or("Currency balance not found")?;
        if bal.available() < amount {
            return Err("Insufficient available balance to lock".to_string());
        }
        bal.locked += amount;
        Ok(())
    }

    pub fn unlock(&mut self, currency: &Currency, amount: f64) {
        if let Some(bal) = self.balances.get_mut(currency) {
            bal.locked = (bal.locked - amount).max(0.0);
        }
    }
}
