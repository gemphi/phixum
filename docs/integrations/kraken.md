# Kraken Spot & Futures Integration Guide

`phixum-adapters::kraken` provides robust market data ingestion and authenticated order execution for **Kraken Spot and Kraken Futures (Crypto Facilities)**.

---

## 1. Architectural Topology

```
       +-------------------------------------------------------+
       |             PHIXUM Strategy / Router Engine           |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |                  KrakenAdapter Gateway                |
       |                                                       |
       |  • Dual-Venue Multiplexer (Spot & Futures Endpoints)  |
       |  • SHA256 / SHA512 Base64 Request HMAC Signer         |
       |  • WebSocket V2 Streaming Parser                      |
       +-------------------------------------------------------+
                                  │
                 +----------------┴----------------+
                 │                                 │
                 │ (REST Execution Fast-Path)      │ (WebSocket V2 Feed)
                 ▼                                 ▼
   +---------------------------+     +---------------------------+
   | Kraken REST API Gateway   |     | Kraken WebSocket V2 API   |
   | • POST /0/private/AddOrder|     | • wss://ws.kraken.com/v2  |
   | • POST /0/private/Cancel  |     | • Channel: book (Depth)   |
   | • GET /0/private/OpenOrder|     | • Channel: trade (Ticks)  |
   +---------------------------+     +---------------------------+
```

---

## 2. Supported Instrument Normalization

Kraken uses legacy pair codes (`XXBTZUSD`) alongside modern product tickers:

| Unified `InstrumentId` | Product Type | Kraken Pair Code | Tick Size |
| :--- | :--- | :--- | :---: |
| `BTCUSDT` / `BTC-USD` | Spot Market | `XBT/USD` (`XXBTZUSD`) | `$0.10` |
| `ETHUSDT` / `ETH-USD` | Spot Market | `ETH/USD` (`XETHZUSD`) | `$0.01` |
| `PI_XBTUSD` | Multi-Collateral Futures | `PF_XBTUSD` | `$0.50` |
| `SOLUSDT` / `SOL-USD` | Spot Market | `SOL/USD` | `$0.01` |

---

## 3. Kraken Request Signing Formulation

Kraken requires a strictly monotonic millisecond nonce, `API-Key`, and an `API-Sign` header calculated via SHA-256 and HMAC-SHA-512:

$$\text{PostData} = \text{nonce} + \text{body}$$
$$\text{Message} = \text{URIPath} + \text{SHA-256}(\text{nonce} + \text{PostData})$$
$$\text{API-Sign} = \text{Base64}(\text{HMAC-SHA-512}(\text{Base64Decode}(\text{apiSecret}), \text{Message}))$$

```rust
use phixum_adapters::VenueCredentials;
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

let creds = VenueCredentials::new("YOUR_KRAKEN_KEY", "YOUR_KRAKEN_SECRET");
let mut adapter = phixum_adapters::KrakenAdapter::new(creds, false);

let order = OrderRequest::limit(
    InstrumentId::new("XBT/USD".to_string()),
    OrderSide::Buy,
    0.5,
    65000.0,
    1,
);

let order_id = adapter.submit_order(&order).await;
println!("Kraken Order ID: {:?}", order_id);
```

---

## 4. Rate Limits & Reconnection Protocol

- **Spot Call Tier**: Tier 4 Pro accounts have a rate limit bucket capacity of 20 with a decay rate of 1 token / second.
- **WebSocket V2 Feed**: Subscribes to `book` with `depth: 25` and `trade` feeds.

---

## 5. Complete Configuration Specification

```toml
[adapters.kraken]
api_key = "YOUR_KRAKEN_KEY"
api_secret = "YOUR_KRAKEN_SECRET"
is_testnet = false
ws_endpoint = "wss://ws.kraken.com/v2"
rest_endpoint = "https://api.kraken.com"
max_concurrent_requests = 40
request_timeout_ms = 1200
```

---

## 6. Related Documentation & Guides

- [Multi-Venue Exchange Adapters Architecture](../concepts/adapters.md)
- [Pre-Trade Risk Gateway & Collateral Controls](../concepts/risk.md)
- [Historical Simulation & Backtesting](../concepts/backtesting.md)
