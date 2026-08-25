//! phixum-portfolio - Multi-currency account balance management, position bookkeeping, and margin calculations for options portfolios.

pub mod account;
pub mod margin;
pub mod position;

pub use account::{Account, AccountBalance};
pub use margin::{MarginCalculator, MarginRequirement};
pub use position::{Position, PositionSide};

#[cfg(test)]
mod tests {
    use super::*;
    use phixum_core::Currency;
    use phixum_model::InstrumentId;

    #[test]
    fn test_account_balances() {
        let mut acct = Account::new("MAIN-001");
        acct.deposit(Currency::usd(), 100_000.0);
        acct.deposit(Currency::btc(), 2.5);

        assert_eq!(acct.get_balance(&Currency::usd()), 100_000.0);
        assert_eq!(acct.get_balance(&Currency::btc()), 2.5);

        assert!(acct.withdraw(&Currency::usd(), 20_000.0).is_ok());
        assert_eq!(acct.get_balance(&Currency::usd()), 80_000.0);
    }

    #[test]
    fn test_position_tracking() {
        let inst = InstrumentId::new("BTC-26AUG26-65000-C".to_string());
        let mut pos = Position::new(inst);

        pos.apply_fill(2.0, 3500.0); // Buy 2 @ 3500
        assert_eq!(pos.quantity, 2.0);
        assert_eq!(pos.avg_entry_price, 3500.0);

        pos.apply_fill(-1.0, 4000.0); // Sell 1 @ 4000 -> Realized PnL = +500
        assert_eq!(pos.quantity, 1.0);
        assert_eq!(pos.realized_pnl, 500.0);
    }
}
