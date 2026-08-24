# BitMEX Perpetual Swaps & Grid Quoting Integration Guide

`phixum-adapters::bitmex` provides high-throughput order entry and real-time streaming market data for **BitMEX XBT Perpetual Swaps and Futures**.

---

## 1. Architectural Topology

```
       +-------------------------------------------------------+
       |             PHIXUM Strategy / Router Engine           |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |                  BitMEXAdapter Gateway                |
       |                                                       |
       |  • High-Throughput Batch Order API (Bulk Placement)   |
       |  • API-Key / API-Expires HMAC-SHA256 Signer           |
       |  • WebSocket orderBookL2_25 Streaming Ingress         |
       +-------------------------------------------------------+
                                  │
                 +----------------┴----------------+
                 │                                 │
                 │ (REST Bulk Execution)           │ (WebSocket Data Feeds)
                 ▼                                 ▼
   +---------------------------+     +---------------------------+
   | BitMEX REST API Gateway   |     | BitMEX Real-Time WSS      |
   | • POST /api/v1/order/bulk |     | • wss://ws.bitmex.com/real|
   | • DELETE /api/v1/order/all|     | • Topic: orderBookL2_25   |
   | • GET /api/v1/position    |     | • Topic: trade            |
   +---------------------------+     +---------------------------+
```

---

## 2. Supported Instrument Types & Symbol Normalization

| Unified `InstrumentId` | BitMEX Symbol | Contract Type | Multiplier |
| :--- | :--- | :--- | :---: |
| `BTC-USD-PERP` | `XBTUSD` | Inverse Perpetual Swap | 1 USD = 1 Contract |
| `ETH-USD-PERP` | `ETHUSD` | Quanto Perpetual Swap | 0.000001 XBT / ETH |
| `SOL-USD-PERP` | `SOLUSDT` | Linear Perpetual Swap | 1 USDT / SOL |

---

## 3. BitMEX HMAC-SHA256 Request Signing

BitMEX requires `api-key`, `api-expires` (UNIX epoch seconds), and `api-signature`:

$$\text{SignPayload} = \text{VERB} + \text{PATH} + \text{api-expires} + \text{POSTDATA}$$
$$\text{api-signature} = \text{Hex}(\text{HMAC-SHA-256}(\text{apiSecret}, \text{SignPayload}))$$

```rust
use phixum_adapters::VenueCredentials;
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

let creds = VenueCredentials::new("YOUR_BITMEX_KEY", "YOUR_BITMEX_SECRET");
let mut adapter = phixum_adapters::BitmexAdapter::new(creds, false);

// Place 1000 XBTUSD Contracts @ $65,000.00
let order = OrderRequest::limit(
    InstrumentId::new("XBTUSD".to_string()),
    OrderSide::Buy,
    1000.0,
    65000.0,
    1,
);

let order_id = adapter.submit_order(&order).await;
println!("BitMEX Order ID: {:?}", order_id);
```

---

## 4. Complete Configuration Specification

```toml
[adapters.bitmex]
api_key = "YOUR_BITMEX_KEY"
api_secret = "YOUR_BITMEX_SECRET"
is_testnet = false
ws_endpoint = "wss://ws.bitmex.com/realtime"
rest_endpoint = "https://www.bitmex.com"
max_concurrent_requests = 100
request_timeout_ms = 1000
```

---

## 5. Related Documentation & Guides

- [Multi-Venue Exchange Adapters Architecture](../concepts/adapters.md)
- [Pre-Trade Risk Gateway & Collateral Controls](../concepts/risk.md)
- [Algorithmic Slicing & TWAP Execution](../concepts/execution.md)
