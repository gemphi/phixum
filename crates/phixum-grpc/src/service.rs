use phixum_model::PortfolioGreeks;

/// Minimal service state for live API queries.
#[derive(Debug, Clone, Default)]
pub struct PHIXUMServiceState {
    portfolio_greeks: Option<PortfolioGreeks>,
}

impl PHIXUMServiceState {
    /// Creates empty service state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores the latest portfolio Greeks snapshot.
    pub fn set_portfolio_greeks(&mut self, greeks: PortfolioGreeks) {
        self.portfolio_greeks = Some(greeks);
    }

    /// Reads the latest portfolio Greeks snapshot.
    pub fn portfolio_greeks(&self) -> Option<&PortfolioGreeks> {
        self.portfolio_greeks.as_ref()
    }
}
