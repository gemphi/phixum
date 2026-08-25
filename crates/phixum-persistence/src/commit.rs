use phixum_model::FillEvent;

/// Three-phase fill commit state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitPhase {
    /// Fill has been staged but not confirmed.
    Pending,
    /// Fill staging has been confirmed.
    Confirmed,
    /// Fill has been promoted to committed storage.
    Committed,
}

/// Fill record plus commit phase.
#[derive(Debug, Clone)]
pub struct PendingFill {
    /// Fill payload.
    pub fill: FillEvent,
    /// Current commit phase.
    pub phase: CommitPhase,
}

impl PendingFill {
    /// Creates a staged pending fill.
    pub fn new(fill: FillEvent) -> Self {
        Self {
            fill,
            phase: CommitPhase::Pending,
        }
    }

    /// Marks the fill as confirmed.
    pub fn confirm(&mut self) {
        self.phase = CommitPhase::Confirmed;
    }

    /// Marks the fill as committed.
    pub fn commit(&mut self) {
        self.phase = CommitPhase::Committed;
    }
}
