# Polymarket Prediction Markets Integration Guide

`phixum-adapters::polymarket` provides execution, market making, and order book streaming for **Polymarket Conditional Token Framework (CTF) Prediction Markets**.

---

## 1. Architectural Topology

```
       +-------------------------------------------------------+
       |             PHIXUM Strategy / Router Engine           |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |               PolymarketAdapter Gateway               |
       |                                                       |
       |  • Conditional Token Framework (CTF) Binary Parsing   |
       |  • EIP-712 Order Signing & CLOB Nonce Management      |
       |  • Fair-Value Probability Pricing Estimators          |
       +-------------------------------------------------------+
                                  │
                 +----------------┴----------------+
                 │                                 │
                 │ (CLOB REST Execution Fast-Path) │ (WebSocket Order Book Feed)
                 ▼                                 ▼
   +---------------------------+     +---------------------------+
   | Polymarket CLOB REST API  |     | Polymarket WebSocket API  |
   | • POST /order             |     | • wss://ws-subscriptions  |
   | • DELETE /order           |     |   .polymarket.com/ws/     |
   | • GET /book?token_id=...  |     | • Topic: market           |
   +---------------------------+     +---------------------------+
```

---

## 2. Conditional Token Model & Probability Normalization

Prediction markets trade binary outcome tokens where each outcome token expires at either `$1.00` (Event Occurred) or `$0.00` (Event Did Not Occur). 

$$\text{Implied Probability } P(\text{YES}) = \frac{\text{Price}_{\text{YES}}}{\text{Price}_{\text{YES}} + \text{Price}_{\text{NO}}} \approx \text{Price}_{\text{YES}} \in [0.0, 1.0]$$

| Unified `InstrumentId` | Market Condition | Token Outcome | CLOB Token ID |
| :--- | :--- | :--- | :--- |
| `POLY-FED-RATE-CUT-SEP24-YES` | Fed Rate Cut in Sep 2024 | YES | `0x1111...` |
| `POLY-FED-RATE-CUT-SEP24-NO` | Fed Rate Cut in Sep 2024 | NO | `0x2222...` |
| `POLY-BTC-100K-2024-YES` | BTC Reaches $100k in 2024 | YES | `0x3333...` |

---

## 3. Cryptographic Order Construction & Placement

```rust
use phixum_adapters::VenueCredentials;
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

let mut creds = VenueCredentials::new("YOUR_POLY_KEY", "YOUR_POLY_SECRET");
creds.set_passphrase("YOUR_POLY_PASSPHRASE");

let mut adapter = phixum_adapters::PolymarketAdapter::new(creds, false);

// Quote YES token @ $0.62 (62% Implied Probability)
let order = OrderRequest::limit(
    InstrumentId::new("POLY-FED-RATE-CUT-SEP24-YES".to_string()),
    OrderSide::Buy,
    500.0, // 500 Contracts
    0.62,  // $0.62 / Contract
    1,
);

let result = adapter.submit_order(&order).await;
println!("Polymarket Order Submitted: {:?}", result);
```

---

## 4. Complete Configuration Specification

```toml
[adapters.polymarket]
api_key = "YOUR_POLYMARKET_API_KEY"
api_secret = "YOUR_POLYMARKET_API_SECRET"
passphrase = "YOUR_POLYMARKET_PASSPHRASE"
is_testnet = false
ws_endpoint = "wss://ws-subscriptions-clob.polymarket.com/ws/market"
rest_endpoint = "https://clob.polymarket.com"
max_concurrent_requests = 50
request_timeout_ms = 1500
```

---

## 5. Related Documentation & Guides

- [Multi-Venue Exchange Adapters Architecture](../concepts/adapters.md)
- [Pre-Trade Risk Gateway & Collateral Controls](../concepts/risk.md)
- [Algorithmic Slicing & TWAP Execution](../concepts/execution.md)
