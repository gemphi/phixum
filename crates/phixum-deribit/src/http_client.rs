//! HTTP client for Deribit REST API.
//!
//! This module provides HTTP client functionality for accessing the
//! Deribit REST API for instrument data, account information, etc.

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::time::Duration;
use tracing::debug;

use super::{
    DeribitAccountSummary, DeribitConfig, DeribitInstrument, DeribitOrder, DeribitPosition,
};

/// HTTP client for Deribit API.
#[derive(Debug)]
pub struct DeribitHttpClient {
    /// HTTP client
    client: Client,
    /// Configuration
    config: DeribitConfig,
    /// Access token
    access_token: std::sync::Mutex<Option<String>>,
}

impl DeribitHttpClient {
    /// Create a new HTTP client.
    ///
    /// # Arguments
    /// * `config` - Deribit configuration
    ///
    /// # Returns
    /// A new HTTP client
    pub fn new(config: DeribitConfig) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.http_timeout_secs))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            config,
            access_token: std::sync::Mutex::new(None),
        }
    }

    /// Authenticate with the Deribit API.
    ///
    /// # Returns
    /// * `Ok(())` if authentication succeeds
    /// * `Err(String)` if authentication fails
    pub async fn authenticate(&self) -> Result<(), String> {
        if self.config.api_key.is_none() || self.config.api_secret.is_none() {
            return Err("API credentials not configured".to_string());
        }

        let auth_request = AuthRequest {
            grant_type: "client_credentials".to_string(),
            client_id: self.config.api_key.clone().unwrap(),
            client_secret: self.config.api_secret.clone().unwrap(),
        };

        let response = self
            .client
            .post(&format!("{}/public/auth", self.config.http_url()))
            .json(&auth_request)
            .send()
            .await
            .map_err(|e| format!("Failed to send auth request: {}", e))?;

        if response.status().is_success() {
            let auth_response: AuthResponse = response
                .json()
                .await
                .map_err(|e| format!("Failed to parse auth response: {}", e))?;

            let mut token = self.access_token.lock().unwrap();
            *token = Some(auth_response.result.access_token);

            debug!("Successfully authenticated with Deribit API");
            Ok(())
        } else {
            let error_text = response.text().await.unwrap_or_default();
            Err(format!("Authentication failed: {}", error_text))
        }
    }

    /// Get available instruments for an underlying.
    ///
    /// # Arguments
    /// * `underlying` - The underlying symbol (e.g., "BTC", "ETH")
    /// * `kind` - The instrument kind (e.g., "option", "future")
    ///
    /// # Returns
    /// * `Ok(Vec<DeribitInstrument>)` - List of instruments
    /// * `Err(String)` - If request fails
    pub async fn get_instruments(
        &self,
        underlying: &str,
        kind: &str,
    ) -> Result<Vec<DeribitInstrument>, String> {
        let url = format!(
            "{}/public/get_instruments?currency={}&expired=false&kind={}",
            self.config.http_url(),
            underlying,
            kind
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Failed to get instruments: {}", e))?;

        if response.status().is_success() {
            let api_response: ApiResponse<Vec<DeribitInstrument>> = response
                .json()
                .await
                .map_err(|e| format!("Failed to parse instruments response: {}", e))?;

            Ok(api_response.result)
        } else {
            let error_text = response.text().await.unwrap_or_default();
            Err(format!("Failed to get instruments: {}", error_text))
        }
    }

    /// Get account summary.
    ///
    /// # Returns
    /// * `Ok(DeribitAccountSummary)` - Account information
    /// * `Err(String)` - If request fails
    pub async fn get_account_summary(&self) -> Result<DeribitAccountSummary, String> {
        self.ensure_authenticated().await?;

        let url = format!("{}/private/get_account_summary", self.config.http_url());

        let response = self
            .client
            .get(&url)
            .header(
                "Authorization",
                format!("Bearer {}", self.get_access_token()),
            )
            .send()
            .await
            .map_err(|e| format!("Failed to get account summary: {}", e))?;

        if response.status().is_success() {
            let api_response: ApiResponse<DeribitAccountSummary> = response
                .json()
                .await
                .map_err(|e| format!("Failed to parse account summary response: {}", e))?;

            Ok(api_response.result)
        } else {
            let error_text = response.text().await.unwrap_or_default();
            Err(format!("Failed to get account summary: {}", error_text))
        }
    }

    /// Get current positions.
    ///
    /// # Returns
    /// * `Ok(Vec<DeribitPosition>)` - List of positions
    /// * `Err(String)` - If request fails
    pub async fn get_positions(&self) -> Result<Vec<DeribitPosition>, String> {
        self.ensure_authenticated().await?;

        let url = format!("{}/private/get_positions", self.config.http_url());

        let response = self
            .client
            .get(&url)
            .header(
                "Authorization",
                format!("Bearer {}", self.get_access_token()),
            )
            .send()
            .await
            .map_err(|e| format!("Failed to get positions: {}", e))?;

        if response.status().is_success() {
            let api_response: ApiResponse<Vec<DeribitPosition>> = response
                .json()
                .await
                .map_err(|e| format!("Failed to parse positions response: {}", e))?;

            Ok(api_response.result)
        } else {
            let error_text = response.text().await.unwrap_or_default();
            Err(format!("Failed to get positions: {}", error_text))
        }
    }

    /// Get open orders.
    ///
    /// # Returns
    /// * `Ok(Vec<DeribitOrder>)` - List of open orders
    /// * `Err(String)` - If request fails
    pub async fn get_open_orders(&self) -> Result<Vec<DeribitOrder>, String> {
        self.ensure_authenticated().await?;

        let url = format!("{}/private/get_open_orders", self.config.http_url());

        let response = self
            .client
            .get(&url)
            .header(
                "Authorization",
                format!("Bearer {}", self.get_access_token()),
            )
            .send()
            .await
            .map_err(|e| format!("Failed to get open orders: {}", e))?;

        if response.status().is_success() {
            let api_response: ApiResponse<Vec<DeribitOrder>> = response
                .json()
                .await
                .map_err(|e| format!("Failed to parse open orders response: {}", e))?;

            Ok(api_response.result)
        } else {
            let error_text = response.text().await.unwrap_or_default();
            Err(format!("Failed to get open orders: {}", error_text))
        }
    }

    /// Place an order.
    ///
    /// # Arguments
    /// * `instrument_name` - The instrument name
    /// * `side` - Order side ("buy" or "sell")
    /// * `order_type` - Order type ("limit" or "market")
    /// * `amount` - Order amount
    /// * `price` - Order price (for limit orders)
    /// * `client_order_id` - Optional client order ID
    ///
    /// # Returns
    /// * `Ok(DeribitOrder)` - The placed order
    /// * `Err(String)` - If request fails
    pub async fn place_order(
        &self,
        instrument_name: &str,
        side: &str,
        order_type: &str,
        amount: f64,
        price: Option<f64>,
        client_order_id: Option<&str>,
    ) -> Result<DeribitOrder, String> {
        self.ensure_authenticated().await?;

        let mut params = json!({
            "instrument_name": instrument_name,
            "amount": amount,
            "type": order_type,
        });

        if let Some(p) = price {
            params["price"] = json!(p);
        }

        if let Some(id) = client_order_id {
            params["client_order_id"] = json!(id);
        }

        let url = format!("{}/private/buy", self.config.http_url());
        let url = if side == "sell" {
            format!("{}/private/sell", self.config.http_url())
        } else {
            url
        };

        let response = self
            .client
            .post(&url)
            .header(
                "Authorization",
                format!("Bearer {}", self.get_access_token()),
            )
            .json(&params)
            .send()
            .await
            .map_err(|e| format!("Failed to place order: {}", e))?;

        if response.status().is_success() {
            let api_response: ApiResponse<DeribitOrder> = response
                .json()
                .await
                .map_err(|e| format!("Failed to parse place order response: {}", e))?;

            Ok(api_response.result)
        } else {
            let error_text = response.text().await.unwrap_or_default();
            Err(format!("Failed to place order: {}", error_text))
        }
    }

    /// Cancel an order.
    ///
    /// # Arguments
    /// * `order_id` - The order ID to cancel
    ///
    /// # Returns
    /// * `Ok(DeribitOrder)` - The cancelled order
    /// * `Err(String)` - If request fails
    pub async fn cancel_order(&self, order_id: &str) -> Result<DeribitOrder, String> {
        self.ensure_authenticated().await?;

        let params = json!({
            "order_id": order_id,
        });

        let response = self
            .client
            .post(&format!("{}/private/cancel", self.config.http_url()))
            .header(
                "Authorization",
                format!("Bearer {}", self.get_access_token()),
            )
            .json(&params)
            .send()
            .await
            .map_err(|e| format!("Failed to cancel order: {}", e))?;

        if response.status().is_success() {
            let api_response: ApiResponse<DeribitOrder> = response
                .json()
                .await
                .map_err(|e| format!("Failed to parse cancel order response: {}", e))?;

            Ok(api_response.result)
        } else {
            let error_text = response.text().await.unwrap_or_default();
            Err(format!("Failed to cancel order: {}", error_text))
        }
    }

    /// Ensure the client is authenticated.
    async fn ensure_authenticated(&self) -> Result<(), String> {
        let needs_auth = self.access_token.lock().unwrap().is_none();
        if needs_auth {
            self.authenticate().await
        } else {
            Ok(())
        }
    }

    /// Get the current access token.
    fn get_access_token(&self) -> String {
        self.access_token
            .lock()
            .unwrap()
            .clone()
            .unwrap_or_default()
    }
}

/// Authentication request.
#[derive(Debug, Serialize)]
struct AuthRequest {
    grant_type: String,
    client_id: String,
    client_secret: String,
}

/// Authentication response.
#[derive(Debug, Deserialize)]
struct AuthResponse {
    result: AuthResult,
}

#[derive(Debug, Deserialize)]
struct AuthResult {
    access_token: String,
    refresh_token: String,
}

/// Generic API response wrapper.
#[derive(Debug, Deserialize)]
struct ApiResponse<T> {
    result: T,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_client_creation() {
        let config = DeribitConfig::default();
        let client = DeribitHttpClient::new(config);

        // Test that client can be created
        // In a real test, you'd need to mock the HTTP client
        assert!(true); // Placeholder
    }
}
