# Coinbase Advanced Trade Integration Guide

`phixum-adapters::coinbase` provides high-throughput, low-latency market data streaming and authenticated order execution for **Coinbase Advanced Trade**. It implements the unified `ExchangeAdapter`, `OrderRouter`, and `MarketDataFeed` traits with JSON Web Key (JWK) / ECDSA API key signing, automated WebSocket channel subscriptions, and zero-allocation L2 depth maintenance.

---

## 1. Architectural Topology

```
       +-------------------------------------------------------+
       |             PHIXUM Strategy / Router Engine           |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |                 CoinbaseAdapter Gateway               |
       |                                                       |
       |  • ECDSA (ES256) JWT Request Signer                   |
       |  • Product ID Normalization (BTC-USD, ETH-USD)        |
       |  • Real-Time WebSocket Heartbeat & Keep-Alive         |
       +-------------------------------------------------------+
                                  │
                 +----------------┴----------------+
                 │                                 │
                 │ (REST Execution Fast-Path)      │ (WebSocket Depth & Trades)
                 ▼                                 ▼
   +---------------------------+     +---------------------------+
   | Coinbase Advanced REST    |     | Coinbase Advanced WSS     |
   | • POST /api/v3/brokerage/ |     | • wss://advanced-trade-ws |
   |   orders                  |     |   .coinbase.com           |
   | • POST /api/v3/brokerage/ |     | • Channels: market_trades |
   |   orders/batch_cancel     |     | • Channels: level2        |
   +---------------------------+     +---------------------------+
```

---

## 2. Supported Instrument Normalization & Precision

Coinbase Advanced Trade uses hyphenated product identifiers (`BASE-QUOTE`). `CoinbaseAdapter` normalizes standard `InstrumentId` instances automatically:

| PHIXUM Unified `InstrumentId` | Coinbase Product ID | Base Currency | Quote Currency | Base Min Size | Price Tick Size |
| :--- | :--- | :--- | :--- | :---: | :---: |
| `BTCUSDT` / `BTC-USD` | `BTC-USD` | `BTC` | `USD` | `0.00001` | `$0.01` |
| `ETHUSDT` / `ETH-USD` | `ETH-USD` | `ETH` | `USD` | `0.0001` | `$0.01` |
| `SOLUSDT` / `SOL-USD` | `SOL-USD` | `SOL` | `USD` | `0.01` | `$0.01` |
| `BTCUSDC` / `BTC-USDC` | `BTC-USDC` | `BTC` | `USDC` | `0.00001` | `$0.01` |

---

## 3. JWT & ECDSA Request Authentication

Coinbase Advanced Trade utilizes Cloud Developer Platform (CDP) API keys with ECDSA (Elliptic Curve P-256) signing:

```
Header: { "alg": "ES256", "typ": "JWT", "kid": "organizations/{org_id}/apiKeys/{key_id}" }
Payload: {
  "sub": "organizations/{org_id}/apiKeys/{key_id}",
  "iss": "coinbase-cloud",
  "nbf": 1700000000,
  "exp": 1700000120,
  "uri": "POST api.coinbase.com/api/v3/brokerage/orders"
}
```

```rust
use phixum_adapters::VenueCredentials;
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

// 1. Initialize credentials with CDP API Key Name and Private Key
let creds = VenueCredentials::new(
    "organizations/org-123/apiKeys/key-456",
    "-----BEGIN EC PRIVATE KEY-----\n...\n-----END EC PRIVATE KEY-----"
);

// 2. Instantiate CoinbaseAdapter in live mode
let mut adapter = phixum_adapters::CoinbaseAdapter::new(creds, false);

// 3. Construct Limit Buy Order: 0.5 BTC @ $65,000.00
let order = OrderRequest::limit(
    InstrumentId::new("BTC-USD".to_string()),
    OrderSide::Buy,
    0.5,
    65000.0,
    1,
);

// 4. Submit order asynchronously
let order_id = adapter.submit_order(&order).await;
println!("Submitted Coinbase Order ID: {:?}", order_id);
```

---

## 4. Market Data Channels & Order Book Maintenance

`CoinbaseAdapter` subscribes to the following WebSocket channels:

1. **`market_trades` Channel**:
   - Streams instant trade executions with sequence numbers, side, size, price, and UTC nanosecond timestamps.
   - Dispatched immediately to the strategy `on_tick()` hot path.
2. **`level2` Channel (Batch Mode)**:
   - Initial snapshot yields the full L2 book state.
   - Subsequent `l2_data` delta frames apply incremental quantity updates to `OrderBookL2`.

```json
{
  "channel": "market_trades",
  "client_id": "",
  "timestamp": "2024-01-05T15:30:45.123456789Z",
  "sequence_num": 1234567,
  "events": [
    {
      "type": "update",
      "trades": [
        {
          "trade_id": "99988877",
          "product_id": "BTC-USD",
          "price": "65000.50",
          "size": "0.1500",
          "side": "BUY",
          "time": "2024-01-05T15:30:45.123456789Z"
        }
      ]
    }
  ]
}
```

---

## 5. Rate Limits, Invariants & Error Handling

| Scenario | Coinbase Status Code | Recovery Action |
| :--- | :---: | :--- |
| **REST Rate Limit Exceeded** | HTTP `429 Too Many Requests` (10,000 req/min) | Throttle outbound rate-limiter bucket; buffer non-critical cancels. |
| **Invalid Nonce / Timestamp** | HTTP `401 Unauthorized` | Re-sync local clock against `GET /api/v3/brokerage/time`. |
| **WebSocket Reconnection** | Server TCP FIN / Disconnect | Reconnect after exponential jitter backoff ($100\text{ms} \dots 5000\text{ms}$); request L2 snapshot. |
| **Order Cancel In-Flight** | Server Response Timeout $> 500\text{ms}$ | Track in `InflightTracker`; issue idempotent re-cancel. |

---

## 6. Complete Configuration Specification

```toml
[adapters.coinbase]
api_key = "organizations/org-123/apiKeys/key-456"
api_secret = "-----BEGIN EC PRIVATE KEY-----\nYOUR_KEY\n-----END EC PRIVATE KEY-----"
is_testnet = false
ws_endpoint = "wss://advanced-trade-ws.coinbase.com"
rest_endpoint = "https://api.coinbase.com"
max_concurrent_requests = 50
request_timeout_ms = 1500
```

---

## 7. Related Documentation & Guides

- [Multi-Venue Exchange Adapters Architecture](../concepts/adapters.md)
- [Pre-Trade Risk Gateway & Collateral Controls](../concepts/risk.md)
- [Algorithmic Slicing & TWAP/Iceberg Execution](../concepts/execution.md)
- [Building a Delta-Neutral Market Maker](../tutorials/delta_neutral_quoter.md)
