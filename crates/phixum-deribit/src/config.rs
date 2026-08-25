//! Configuration for the Deribit adapter.

use phixum_network::ExchangeConfig;
use serde::{Deserialize, Serialize};

/// Deribit environment options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeribitEnvironment {
    /// Mainnet production environment
    Mainnet,
    /// Testnet environment for testing
    Testnet,
}

impl DeribitEnvironment {
    /// Get the WebSocket URL for this environment.
    pub fn ws_url(&self) -> &str {
        match self {
            DeribitEnvironment::Mainnet => "wss://www.deribit.com/ws/api/v2",
            DeribitEnvironment::Testnet => "wss://testnet.deribit.com/ws/api/v2",
        }
    }

    /// Get the HTTP base URL for this environment.
    pub fn http_url(&self) -> &str {
        match self {
            DeribitEnvironment::Mainnet => "https://www.deribit.com/api/v2",
            DeribitEnvironment::Testnet => "https://testnet.deribit.com/api/v2",
        }
    }
}

/// Deribit-specific configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeribitConfig {
    /// Exchange environment
    pub environment: DeribitEnvironment,
    /// API key (optional, can be loaded from environment)
    pub api_key: Option<String>,
    /// API secret (optional, can be loaded from environment)
    pub api_secret: Option<String>,
    /// Heartbeat interval in seconds
    pub heartbeat_interval_secs: u64,
    /// Instrument refresh interval in minutes
    pub update_instruments_interval_mins: u64,
    /// Maximum number of retries
    pub max_retries: u32,
    /// Initial retry delay in milliseconds
    pub retry_delay_initial_ms: u64,
    /// Maximum retry delay in milliseconds
    pub retry_delay_max_ms: u64,
    /// WebSocket connection timeout in seconds
    pub ws_timeout_secs: u64,
    /// HTTP request timeout in seconds
    pub http_timeout_secs: u64,
}

impl Default for DeribitConfig {
    fn default() -> Self {
        Self {
            environment: DeribitEnvironment::Testnet,
            api_key: None,
            api_secret: None,
            heartbeat_interval_secs: 30,
            update_instruments_interval_mins: 60,
            max_retries: 3,
            retry_delay_initial_ms: 1000,
            retry_delay_max_ms: 30000,
            ws_timeout_secs: 10,
            http_timeout_secs: 30,
        }
    }
}

impl DeribitConfig {
    /// Create a new configuration for the specified environment.
    ///
    /// # Arguments
    /// * `environment` - The Deribit environment
    ///
    /// # Returns
    /// A new DeribitConfig
    pub fn new(environment: DeribitEnvironment) -> Self {
        Self {
            environment,
            ..Default::default()
        }
    }

    /// Get the WebSocket URL.
    pub fn ws_url(&self) -> String {
        self.environment.ws_url().to_string()
    }

    /// Get the HTTP base URL.
    pub fn http_url(&self) -> String {
        self.environment.http_url().to_string()
    }

    /// Load API credentials from environment variables.
    ///
    /// # Returns
    /// Updated configuration with credentials from environment
    pub fn load_credentials_from_env(mut self) -> Self {
        if self.api_key.is_none() {
            self.api_key = std::env::var("phixum_DERIBIT_API_KEY").ok();
        }
        if self.api_secret.is_none() {
            self.api_secret = std::env::var("phixum_DERIBIT_API_SECRET").ok();
        }
        self
    }

    /// Validate the configuration.
    ///
    /// # Returns
    /// * `Ok(())` if configuration is valid
    /// * `Err(String)` if configuration is invalid
    pub fn validate(&self) -> Result<(), String> {
        if self.api_key.is_none() || self.api_secret.is_none() {
            return Err("API credentials are required for trading operations".to_string());
        }

        if self.heartbeat_interval_secs == 0 {
            return Err("Heartbeat interval must be greater than 0".to_string());
        }

        if self.update_instruments_interval_mins == 0 {
            return Err("Instrument update interval must be greater than 0".to_string());
        }

        if self.max_retries == 0 {
            return Err("Max retries must be greater than 0".to_string());
        }

        Ok(())
    }

    /// Convert to generic ExchangeConfig.
    pub fn to_exchange_config(&self) -> ExchangeConfig {
        ExchangeConfig {
            name: "deribit".to_string(),
            api_key: self.api_key.clone(),
            api_secret: self.api_secret.clone(),
            environment: format!("{:?}", self.environment),
            ws_url: self.ws_url(),
            http_base_url: self.http_url(),
            heartbeat_interval_secs: self.heartbeat_interval_secs,
            max_retries: self.max_retries,
            retry_delay_initial_ms: self.retry_delay_initial_ms,
            retry_delay_max_ms: self.retry_delay_max_ms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deribit_environment_urls() {
        assert_eq!(
            DeribitEnvironment::Mainnet.ws_url(),
            "wss://www.deribit.com/ws/api/v2"
        );
        assert_eq!(
            DeribitEnvironment::Mainnet.http_url(),
            "https://www.deribit.com/api/v2"
        );
        assert_eq!(
            DeribitEnvironment::Testnet.ws_url(),
            "wss://testnet.deribit.com/ws/api/v2"
        );
        assert_eq!(
            DeribitEnvironment::Testnet.http_url(),
            "https://testnet.deribit.com/api/v2"
        );
    }

    #[test]
    fn test_deribit_config_default() {
        let config = DeribitConfig::default();
        assert_eq!(config.environment, DeribitEnvironment::Testnet);
        assert_eq!(config.heartbeat_interval_secs, 30);
        assert_eq!(config.update_instruments_interval_mins, 60);
        assert_eq!(config.max_retries, 3);
    }

    #[test]
    fn test_deribit_config_new() {
        let config = DeribitConfig::new(DeribitEnvironment::Mainnet);
        assert_eq!(config.environment, DeribitEnvironment::Mainnet);
        assert_eq!(config.ws_url(), "wss://www.deribit.com/ws/api/v2");
        assert_eq!(config.http_url(), "https://www.deribit.com/api/v2");
    }

    #[test]
    fn test_config_validation() {
        let mut config = DeribitConfig::new(DeribitEnvironment::Testnet);

        // Missing credentials should fail
        assert!(config.validate().is_err());

        // Add credentials
        config.api_key = Some("test_key".to_string());
        config.api_secret = Some("test_secret".to_string());
        assert!(config.validate().is_ok());

        // Invalid heartbeat interval
        config.heartbeat_interval_secs = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_load_credentials_from_env() {
        let config = DeribitConfig::new(DeribitEnvironment::Testnet);

        // This test would require setting environment variables
        // For now, just ensure the method exists and doesn't panic
        let _config = config.load_credentials_from_env();
    }
}
