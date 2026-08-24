# OKX v5 Unified Trading API Integration Guide

`phixum-adapters::okx` provides high-frequency, low-latency market data ingestion and order routing for the **OKX v5 Unified Trading API** spanning Spot, Margin, Perpetual Swaps, Futures, and European Options.

---

## 1. Architectural Topology

```
       +-------------------------------------------------------+
       |             PHIXUM Strategy / Router Engine           |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |                   OKXAdapter Gateway                  |
       |                                                       |
       |  • OKX v5 Unified Cross-Margin Multi-Currency Mode    |
       |  • Base64 HMAC-SHA256 Request Signer (with Passphrase)|
       |  • Zero-Copy WebSocket Binary/JSON Unpacker           |
       +-------------------------------------------------------+
                                  │
                 +----------------┴----------------+
                 │                                 │
                 │ (REST Execution Fast-Path)      │ (WebSocket Data Streams)
                 ▼                                 ▼
   +---------------------------+     +---------------------------+
   | OKX REST v5 Gateway       |     | OKX v5 WSS Channels       |
   | • POST /api/v5/trade/order|     | • wss://ws.okx.com:8443   |
   | • POST /api/v5/trade/     |     | • Channel: books5         |
   |   cancel-order            |     | • Channel: trades         |
   | • GET /api/v5/account/    |     | • Private: orders         |
   |   balance                 |     +---------------------------+
   +---------------------------+
```

---

## 2. Supported Instrument Types & Symbol Normalization

OKX uses instrument IDs formatted with hyphens (`BTC-USDT-SWAP`):

| Unified `InstrumentId` | OKX `instType` | OKX `instId` | Contract Type |
| :--- | :--- | :--- | :--- |
| `BTCUSDT` | `SPOT` | `BTC-USDT` | Spot Trading |
| `BTC-PERP` | `SWAP` | `BTC-USDT-SWAP` | Linear Perpetual Swap |
| `BTC-USD-SWAP` | `SWAP` | `BTC-USD-SWAP` | Inverse Perpetual Swap |
| `BTC-65000-C-260816` | `OPTION` | `BTC-USD-260816-65000-C` | European Call Option |

---

## 3. OKX v5 Request Signing (HMAC-SHA256 + Passphrase)

OKX requires `OK-ACCESS-KEY`, `OK-ACCESS-SIGN`, `OK-ACCESS-TIMESTAMP` (ISO 8601 UTC with milliseconds), and `OK-ACCESS-PASSPHRASE`:

$$\text{PreHash} = \text{timestamp} + \text{method} + \text{requestPath} + \text{body}$$
$$\text{OK-ACCESS-SIGN} = \text{Base64}(\text{HMAC-SHA256}(\text{secretKey}, \text{PreHash}))$$

```rust
use phixum_adapters::VenueCredentials;
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

let mut creds = VenueCredentials::new("YOUR_OKX_KEY", "YOUR_OKX_SECRET");
creds.set_passphrase("YOUR_OKX_PASSPHRASE");

let mut adapter = phixum_adapters::OkxAdapter::new(creds, false);

let order = OrderRequest::limit(
    InstrumentId::new("BTC-USDT-SWAP".to_string()),
    OrderSide::Buy,
    1.0,
    65000.0,
    1,
);

let order_id = adapter.submit_order(&order).await;
println!("OKX Order Submitted: {:?}", order_id);
```

---

## 4. WebSocket v5 Channels & Order Book Streaming

`OkxAdapter` connects to `wss://ws.okx.com:8443/ws/v5/public`:
- **`books5` Channel**: Fast top-5 order book levels streamed at 10ms intervals.
- **`trades` Channel**: Real-time tick executions with side, price, size, and trade IDs.
- **`orders` Private Channel**: Instant execution and cancelation receipts.

---

## 5. Rate Limits, Invariants & Error Handling

| Scenario | OKX `sCode` / Status | Recovery Action |
| :--- | :---: | :--- |
| **Requests Exceeded** | `50011 Rate limit reached` | Back off request queue; utilize WebSocket order entry where available. |
| **Order Cancel Expired** | `51401 Order does not exist` | Mark order terminated in `InflightTracker`; release collateral. |
| **Passphrase Error** | `50100 Invalid passphrase` | Fatal credential configuration alert. |

---

## 6. Complete Configuration Specification

```toml
[adapters.okx]
api_key = "YOUR_OKX_API_KEY"
api_secret = "YOUR_OKX_API_SECRET"
passphrase = "YOUR_OKX_PASSPHRASE"
is_testnet = false
ws_public_endpoint = "wss://ws.okx.com:8443/ws/v5/public"
ws_private_endpoint = "wss://ws.okx.com:8443/ws/v5/private"
rest_endpoint = "https://www.okx.com"
max_concurrent_requests = 60
request_timeout_ms = 1000
```

---

## 7. Related Documentation & Guides

- [Multi-Venue Exchange Adapters Architecture](../concepts/adapters.md)
- [Pre-Trade Risk Gateway & Collateral Controls](../concepts/risk.md)
- [Historical Simulation & Backtesting](../concepts/backtesting.md)
- [Quick Start Guide](../tutorials/quickstart.md)
