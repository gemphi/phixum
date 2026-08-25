//! Data types for Deribit API responses and WebSocket messages.

use serde::{Deserialize, Serialize};

/// DVOL update from Deribit volatility index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DvolvUpdate {
    /// Index name (e.g., "deribit_volatility_index.btc_usd")
    pub index_name: String,
    /// Current volatility value
    pub volatility: f64,
    /// Timestamp in nanoseconds
    pub ts_event: u64,
}

/// Deribit ticker data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeribitTicker {
    /// Instrument name
    pub instrument_name: String,
    /// Current timestamp
    pub timestamp: i64,
    /// Best bid price
    pub best_bid_price: Option<f64>,
    /// Best bid amount
    pub best_bid_amount: Option<f64>,
    /// Best ask price
    pub best_ask_price: Option<f64>,
    /// Best ask amount
    pub best_ask_amount: Option<f64>,
    /// Last price
    pub last_price: Option<f64>,
    /// Last amount
    pub last_amount: Option<f64>,
    /// 24h volume
    pub volume: Option<f64>,
    /// 24h price change
    pub price_change: Option<f64>,
    /// Mark price
    pub mark_price: Option<f64>,
    /// Index price
    pub index_price: Option<f64>,
    /// Implied volatility
    pub implied_volatility: Option<f64>,
    /// Open interest
    pub open_interest: Option<f64>,
}

impl DeribitTicker {
    /// Convert to a generic market data tick.
    pub fn to_tick_event(&self) -> Option<phixum_network::TickEvent> {
        Some(phixum_network::TickEvent {
            instrument_id: self.instrument_name.clone().into(),
            ts_event: self.timestamp as u64 * 1_000_000, // Convert ms to ns
            bid: self.best_bid_price,
            ask: self.best_ask_price,
            last: self.last_price,
            iv: self.implied_volatility,
            underlying_price: self.index_price,
        })
    }
}

/// Deribit order book data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeribitOrderBook {
    /// Instrument name
    pub instrument_name: String,
    /// Current timestamp
    pub timestamp: i64,
    /// Best bid price
    pub best_bid_price: Option<f64>,
    /// Best bid amount
    pub best_bid_amount: Option<f64>,
    /// Best ask price
    pub best_ask_price: Option<f64>,
    /// Best ask amount
    pub best_ask_amount: Option<f64>,
    /// Bid levels (price, amount)
    pub bids: Vec<(f64, f64)>,
    /// Ask levels (price, amount)
    pub asks: Vec<(f64, f64)>,
}

/// Deribit instrument information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeribitInstrument {
    /// Instrument name
    pub instrument_name: String,
    /// Currency (BTC, ETH, etc.)
    pub currency: String,
    /// Underlying index
    pub underlying_index: Option<String>,
    /// Underlying symbol
    pub underlying_symbol: Option<String>,
    /// Option kind (call/put)
    pub option_type: Option<String>,
    /// Strike price
    pub strike: Option<f64>,
    /// Expiration timestamp
    pub expiration_timestamp: Option<i64>,
    /// Settlement period
    pub settlement_period: Option<String>,
    /// Quote currency
    pub quote_currency: String,
    /// Base currency
    pub base_currency: String,
    /// Price index
    pub price_index: Option<String>,
    /// Is active
    pub is_active: bool,
    /// Minimum trade amount
    pub min_trade_amount: f64,
    /// Price tick size
    pub tick_size: f64,
    /// Amount tick size
    pub amount_tick_size: f64,
}

impl DeribitInstrument {
    /// Convert to a generic CryptoOption.
    pub fn to_crypto_option(&self) -> Option<phixum_model::CryptoOption> {
        if self.strike.is_none() || self.expiration_timestamp.is_none() {
            return None;
        }

        let option_kind = match self.option_type.as_deref() {
            Some("call") => phixum_model::OptionKind::Call,
            Some("put") => phixum_model::OptionKind::Put,
            _ => return None,
        };

        Some(phixum_model::CryptoOption {
            id: self.instrument_name.clone().into(),
            underlying: self.underlying_symbol.clone().unwrap_or_default(),
            option_kind,
            strike_price: self.strike.unwrap(),
            expiration_ns: self.expiration_timestamp.unwrap() as i64 * 1_000_000,
            price_precision: self.tick_size.log10().abs() as u8,
        })
    }
}

/// Deribit order information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeribitOrder {
    /// Order ID
    pub order_id: String,
    /// Client order ID (if provided)
    pub client_order_id: Option<String>,
    /// Instrument name
    pub instrument_name: String,
    /// Order state
    pub order_state: String,
    /// Order type
    pub order_type: String,
    /// Direction (buy/sell)
    pub direction: String,
    /// Amount
    pub amount: f64,
    /// Filled amount
    pub filled_amount: f64,
    /// Price
    pub price: Option<f64>,
    /// Average price
    pub average_price: Option<f64>,
    /// Creation timestamp
    pub creation_timestamp: i64,
    /// Last update timestamp
    pub last_update_timestamp: i64,
}

impl DeribitOrder {
    /// Convert to a generic OpenOrder.
    pub fn to_open_order(&self) -> Option<phixum_network::OpenOrder> {
        let side = match self.direction.as_str() {
            "buy" => phixum_model::OrderSide::Buy,
            "sell" => phixum_model::OrderSide::Sell,
            _ => return None,
        };

        let order_type = match self.order_type.as_str() {
            "limit" => phixum_model::OrderType::Limit,
            "market" => phixum_model::OrderType::Market,
            _ => return None,
        };

        let status = match self.order_state.as_str() {
            "open" | "partially_filled" => "OPEN".to_string(),
            "filled" => "FILLED".to_string(),
            "cancelled" => "CANCELLED".to_string(),
            "rejected" => "REJECTED".to_string(),
            _ => self.order_state.clone(),
        };

        Some(phixum_network::OpenOrder {
            client_order_id: self
                .client_order_id
                .as_ref()
                .and_then(|s| uuid::Uuid::parse_str(s).ok())?,
            exchange_order_id: self.order_id.clone(),
            instrument_id: self.instrument_name.clone().into(),
            side,
            order_type,
            quantity: self.amount,
            price: self.price,
            filled_quantity: self.filled_amount,
            status,
            ts_event: self.creation_timestamp as u64 * 1_000_000,
        })
    }
}

/// Deribit position information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeribitPosition {
    /// Instrument name
    pub instrument_name: String,
    /// Direction (buy/sell)
    pub direction: String,
    /// Size
    pub size: f64,
    /// Average price
    pub average_price: f64,
    /// Delta
    pub delta: Option<f64>,
    /// Gamma
    pub gamma: Option<f64>,
    /// Vega
    pub vega: Option<f64>,
    /// Theta
    pub theta: Option<f64>,
    /// Unrealized PnL
    pub unrealized_pnl: Option<f64>,
}

impl DeribitPosition {
    /// Convert to a generic Position.
    pub fn to_position(&self) -> Option<phixum_network::Position> {
        let side = match self.direction.as_str() {
            "buy" => phixum_model::OrderSide::Buy,
            "sell" => phixum_model::OrderSide::Sell,
            _ => return None,
        };

        Some(phixum_network::Position {
            instrument_id: self.instrument_name.clone().into(),
            size: self.size,
            entry_price: self.average_price,
            market_value: self.size * self.average_price,
            unrealized_pnl: self.unrealized_pnl.unwrap_or(0.0),
            side,
        })
    }
}

/// Deribit trade information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeribitTrade {
    /// Trade ID
    pub trade_id: String,
    /// Instrument name
    pub instrument_name: String,
    /// Trade timestamp
    pub trade_timestamp: i64,
    /// Trade price
    pub price: f64,
    /// Trade amount
    pub amount: f64,
    /// Direction (buy/sell)
    pub direction: String,
    /// Order ID
    pub order_id: String,
}

/// Deribit account summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeribitAccountSummary {
    /// Total balance in USD
    pub total_balance_usd: f64,
    /// Available balance in USD
    pub available_balance_usd: f64,
    /// Margin used in USD
    pub margin_used_usd: f64,
    /// Maintenance margin in USD
    pub maintenance_margin_usd: f64,
    /// Initial margin in USD
    pub initial_margin_usd: f64,
}

impl DeribitAccountSummary {
    /// Convert to a generic AccountSummary.
    pub fn to_account_summary(&self) -> phixum_network::AccountSummary {
        phixum_network::AccountSummary {
            available_collateral_usd: self.available_balance_usd,
            total_balance_usd: self.total_balance_usd,
            margin_used_usd: self.margin_used_usd,
            currency: "USD".to_string(),
        }
    }
}

/// WebSocket message types.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method", content = "params")]
pub enum WebSocketMessage {
    /// Authentication response
    #[serde(rename = "public/auth")]
    AuthResponse {
        /// Access token
        access_token: String,
        /// Refresh token
        refresh_token: String,
    },

    /// Ticker notification
    #[serde(rename = "ticker")]
    Ticker {
        /// Channel name
        channel: String,
        /// Data
        data: DeribitTicker,
    },

    /// Order book notification
    #[serde(rename = "orderbook")]
    OrderBook {
        /// Channel name
        channel: String,
        /// Data
        data: DeribitOrderBook,
    },

    /// Trade notification
    #[serde(rename = "trades")]
    Trades {
        /// Channel name
        channel: String,
        /// Data
        data: Vec<DeribitTrade>,
    },

    /// User order notification
    #[serde(rename = "user.order")]
    UserOrder {
        /// Channel name
        channel: String,
        /// Data
        data: DeribitOrder,
    },

    /// User trades notification
    #[serde(rename = "user.trades")]
    UserTrades {
        /// Channel name
        channel: String,
        /// Data
        data: Vec<DeribitTrade>,
    },

    /// Heartbeat
    #[serde(rename = "heartbeat")]
    Heartbeat {
        /// Timestamp
        timestamp: i64,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deribit_ticker_conversion() {
        let ticker = DeribitTicker {
            instrument_name: "BTC-25DEC24-50000-C".to_string(),
            timestamp: 1640995200000, // 2022-01-01 00:00:00 UTC
            best_bid_price: Some(1000.0),
            best_bid_amount: Some(1.0),
            best_ask_price: Some(1010.0),
            best_ask_amount: Some(1.0),
            last_price: Some(1005.0),
            last_amount: Some(0.5),
            volume: Some(100.0),
            price_change: Some(5.0),
            mark_price: Some(1005.0),
            index_price: Some(50000.0),
            implied_volatility: Some(0.8),
            open_interest: Some(50.0),
        };

        let tick_event = ticker.to_tick_event();
        assert!(tick_event.is_some());

        let tick = tick_event.unwrap();
        assert_eq!(tick.instrument_id.as_str(), "BTC-25DEC24-50000-C");
        assert_eq!(tick.bid, Some(1000.0));
        assert_eq!(tick.ask, Some(1010.0));
        assert_eq!(tick.last, Some(1005.0));
        assert_eq!(tick.iv, Some(0.8));
        assert_eq!(tick.underlying_price, Some(50000.0));
    }

    #[test]
    fn test_deribit_instrument_conversion() {
        let instrument = DeribitInstrument {
            instrument_name: "BTC-25DEC24-50000-C".to_string(),
            currency: "BTC".to_string(),
            underlying_index: Some("btc_usd".to_string()),
            underlying_symbol: Some("BTC".to_string()),
            option_type: Some("call".to_string()),
            strike: Some(50000.0),
            expiration_timestamp: Some(1835328000000), // 2028-03-25
            settlement_period: Some("daily".to_string()),
            quote_currency: "USD".to_string(),
            base_currency: "BTC".to_string(),
            price_index: Some("btc_usd".to_string()),
            is_active: true,
            min_trade_amount: 0.1,
            tick_size: 0.01,
            amount_tick_size: 0.01,
        };

        let crypto_option = instrument.to_crypto_option();
        assert!(crypto_option.is_some());

        let option = crypto_option.unwrap();
        assert_eq!(option.id.as_str(), "BTC-25DEC24-50000-C");
        assert_eq!(option.underlying, "BTC");
        assert_eq!(option.option_kind, phixum_model::OptionKind::Call);
        assert_eq!(option.strike_price, 50000.0);
        assert_eq!(option.expiration_ns, 1835328000000000000);
    }
}
