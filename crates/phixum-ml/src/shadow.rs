use crate::params::StrategyParams;

/// Shadow-mode observation comparing live and candidate parameters.
#[derive(Debug, Clone)]
pub struct ShadowObservation {
    /// Live strategy parameters.
    pub live: StrategyParams,
    /// Candidate strategy parameters.
    pub candidate: StrategyParams,
    /// Hypothetical PnL difference.
    pub pnl_delta: f64,
}

/// Shadow-mode logger facade.
#[derive(Debug, Default, Clone)]
pub struct ShadowMode {
    observations: Vec<ShadowObservation>,
}

impl ShadowMode {
    /// Creates an empty shadow-mode recorder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a shadow-mode observation.
    pub fn record(&mut self, observation: ShadowObservation) {
        self.observations.push(observation);
    }

    /// Returns recorded observations.
    pub fn observations(&self) -> &[ShadowObservation] {
        &self.observations
    }
}
