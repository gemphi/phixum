use serde::{Deserialize, Serialize};

/// Top-level phixum runtime configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhixumConfig {
    /// gRPC listen address.
    pub grpc_listen_addr: String,
    /// Prometheus metrics port.
    pub metrics_port: u16,
    /// Initial risk collateral in USD.
    pub initial_collateral_usd: f64,
}

impl Default for PhixumConfig {
    fn default() -> Self {
        Self {
            grpc_listen_addr: "0.0.0.0:50051".to_string(),
            metrics_port: 9090,
            initial_collateral_usd: 50_000.0,
        }
    }
}

impl PhixumConfig {
    /// Validates runtime configuration.
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        if self.grpc_listen_addr.trim().is_empty() {
            errors.push("grpc_listen_addr must not be empty".to_string());
        }
        if self.initial_collateral_usd <= 0.0 {
            errors.push("initial_collateral_usd must be positive".to_string());
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
