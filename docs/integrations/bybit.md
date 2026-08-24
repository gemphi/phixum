# Bybit Unified Trading Account (UTA) Integration Guide

`phixum-adapters::bybit` provides native, ultra-low-latency market data streaming and order routing for **Bybit Unified Trading Account (UTA)** across Linear Perpetual Swaps, Inverse Futures, Spot Markets, and European Options.

---

## 1. Architectural Topology

```
       +-------------------------------------------------------+
       |             PHIXUM Strategy / Router Engine           |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |                  BybitAdapter Gateway                 |
       |                                                       |
       |  • Unified Trading Account (UTA) Multi-Asset Margining|
       |  • HMAC-SHA256 Request Nonce Signer                   |
       |  • WebSocket V5 Binary & JSON Stream Parser           |
       +-------------------------------------------------------+
                                  │
                 +----------------┴----------------+
                 │                                 │
                 │ (REST Execution Fast-Path)      │ (WebSocket V5 Data Streams)
                 ▼                                 ▼
   +---------------------------+     +---------------------------+
   | Bybit REST V5 Gateway     |     | Bybit V5 WSS Multiplexer  |
   | • POST /v5/order/create   |     | • wss://stream.bybit.com  |
   | • POST /v5/order/cancel   |     | • Public: orderbook.50    |
   | • GET /v5/position/list   |     | • Private: execution.fast |
   +---------------------------+     +---------------------------+
```

---

## 2. Supported Instrument Categories & Symbol Normalization

Bybit V5 organizes trading instruments into dedicated categories:

| Unified `InstrumentId` | Bybit Category | Bybit Symbol | Settlement Currency | Tick Size |
| :--- | :--- | :--- | :---: | :---: |
| `BTCUSDT` / `BTC-PERP` | `linear` | `BTCUSDT` | `USDT` | `$0.10` |
| `ETHUSDT` / `ETH-PERP` | `linear` | `ETHUSDT` | `USDT` | `$0.01` |
| `BTCUSD_PERP` | `inverse` | `BTCUSD` | `BTC` | `$0.50` |
| `BTC-65000-C-260816` | `option` | `BTC-16AUG26-65000-C` | `USDC` | `$1.00` |
| `BTC_SPOT` | `spot` | `BTCUSDT` | `USDT` | `$0.01` |

---

## 3. Bybit V5 Request Signing & Header Construction

Every private REST call requires headers containing `X-BAPI-API-KEY`, `X-BAPI-TIMESTAMP`, `X-BAPI-RECV-WINDOW` (default 5000ms), and an HMAC-SHA256 `X-BAPI-SIGN`:

$$\text{PayloadString} = \text{timestamp} + \text{apiKey} + \text{recvWindow} + \text{body}$$
$$\text{X-BAPI-SIGN} = \text{HMAC-SHA256}(\text{apiSecret}, \text{PayloadString})$$

```rust
use phixum_adapters::VenueCredentials;
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

// 1. Configure credentials
let creds = VenueCredentials::new("YOUR_BYBIT_KEY", "YOUR_BYBIT_SECRET");

// 2. Instantiate BybitAdapter in mainnet mode
let mut adapter = phixum_adapters::BybitAdapter::new(creds, false);

// 3. Submit 1.0 BTC Linear Perpetual Limit Order @ $65,000.00
let order = OrderRequest::limit(
    InstrumentId::new("BTC-PERP".to_string()),
    OrderSide::Buy,
    1.0,
    65000.0,
    1,
);

let order_id = adapter.submit_order(&order).await;
println!("Bybit Order Submission Result: {:?}", order_id);
```

---

## 4. WebSocket V5 Public & Private Streams

`BybitAdapter` connects to:
- **Public Stream**: `wss://stream.bybit.com/v5/public/linear`
  - Subscribes to `orderbook.50.BTCUSDT` for continuous L2 depth.
  - Subscribes to `publicTrade.BTCUSDT` for tick executions.
- **Private Stream**: `wss://stream.bybit.com/v5/private`
  - Authenticates via JSON payload `{ "op": "auth", "args": [apiKey, expires, signature] }`.
  - Subscribes to `execution.fast` and `position` streams for instant trade reconciliation.

---

## 5. Rate Limits, Invariants & Error Code Matrix

| Error Scenario | Bybit `retCode` | Recovery Action |
| :--- | :---: | :--- |
| **Rate Limit Triggered** | `10006 Too many visits` | Activate exponential backpressure; delay subsequent order requests. |
| **Insufficient Margin** | `110007 Insufficient balance` | Trigger `MarginCalculator` alert; halt new order sizing. |
| **Position Mode Mismatch** | `110025 Position mode invalid` | Re-align One-Way vs Hedge mode with account configuration. |
| **Socket Disconnection** | TCP Reset / Timeout | Reconnect within 200ms; re-subscribe and request snapshot. |

---

## 6. Complete Configuration Specification

```toml
[adapters.bybit]
api_key = "YOUR_BYBIT_API_KEY"
api_secret = "YOUR_BYBIT_API_SECRET"
is_testnet = false
ws_public_endpoint = "wss://stream.bybit.com/v5/public/linear"
ws_private_endpoint = "wss://stream.bybit.com/v5/private"
rest_endpoint = "https://api.bybit.com"
category = "linear"
max_concurrent_requests = 100
request_timeout_ms = 1000
```

---

## 7. Related Documentation & Guides

- [Multi-Venue Exchange Adapters Architecture](../concepts/adapters.md)
- [Portfolio Ledger & Margining](../concepts/portfolio.md)
- [L2/L3 Order Book Maintenance](../concepts/order_book.md)
- [Historical Simulation & Backtesting](../concepts/backtesting.md)
