/// Thresholds that halt quote generation.
#[derive(Debug, Clone, Copy)]
pub struct CircuitBreakerConfig {
    /// Maximum tolerated bid/ask spread.
    pub max_spread: f64,
    /// Maximum tolerated end-to-end latency in microseconds.
    pub max_latency_us: u64,
}

/// Halts quoting when market or latency thresholds are breached.
#[derive(Debug, Clone, Copy)]
pub struct CircuitBreaker {
    /// Configured circuit breaker thresholds.
    pub config: CircuitBreakerConfig,
}

impl CircuitBreaker {
    /// Creates a circuit breaker.
    pub fn new(config: CircuitBreakerConfig) -> Self {
        Self { config }
    }

    /// Returns true when quoting should halt.
    pub fn should_halt(&self, spread: f64, latency_us: u64) -> bool {
        spread > self.config.max_spread || latency_us > self.config.max_latency_us
    }
}
