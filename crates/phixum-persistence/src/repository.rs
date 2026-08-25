use phixum_model::{FillEvent, PortfolioGreeks};

use crate::commit::PendingFill;

/// In-memory persistence repository used until SQL storage is wired.
#[derive(Debug, Default)]
pub struct PersistenceRepository {
    pending_fills: Vec<PendingFill>,
    committed_fills: Vec<FillEvent>,
    portfolio_snapshots: Vec<PortfolioGreeks>,
}

impl PersistenceRepository {
    /// Creates an empty repository.
    pub fn new() -> Self {
        Self::default()
    }

    /// Stages and commits a fill through the local three-phase flow.
    pub fn commit_fill(&mut self, fill: FillEvent) {
        let mut pending = PendingFill::new(fill.clone());
        pending.confirm();
        pending.commit();
        self.pending_fills.push(pending);
        self.committed_fills.push(fill);
    }

    /// Stores a portfolio Greeks snapshot.
    pub fn commit_portfolio_snapshot(&mut self, snapshot: PortfolioGreeks) {
        self.portfolio_snapshots.push(snapshot);
    }

    /// Returns committed fill count.
    pub fn committed_fill_count(&self) -> usize {
        self.committed_fills.len()
    }
}
