# Binance Multi-Asset Integration Guide

`phixum-adapters::binance` provides an ultra-low-latency, production-ready connector for **Binance Spot, USD-M / COIN-M Futures, and European Options**. It implements the unified `ExchangeAdapter`, `OrderRouter`, and `MarketDataFeed` traits with sub-millisecond HMAC signature generation, automatic WebSocket reconnection with exponential backoff, and L2 depth normalization.

---

## 1. Architectural Topology

```
       +-------------------------------------------------------+
       |             PHIXUM Strategy / Quote Engine            |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |                 BinanceAdapter Gateway                |
       |                                                       |
       |  • Endpoint Multiplexer (Spot, USD-M, COIN-M, Options)|
       |  • Zero-Allocation Symbol Mapping (BTC-PERP -> BTCUSDT)|
       |  • HMAC-SHA256 Nonce Signer                           |
       +-------------------------------------------------------+
                                  │
                 +----------------┴----------------+
                 │                                 │
                 │ (REST Execution Fast Path)      │ (WebSocket Streaming Feed)
                 ▼                                 ▼
   +---------------------------+     +---------------------------+
   | Binance REST API Gateway  |     | Binance WSS Data Streams  |
   | • POST /fapi/v1/order     |     | • wss://fstream.binance   |
   | • DELETE /fapi/v1/order   |     | • Trades: <symbol>@trade  |
   | • GET /fapi/v1/openOrders |     | • Depth: <symbol>@depth   |
   +---------------------------+     +---------------------------+
```

---

## 2. Supported Instrument Types & Symbol Normalization

Binance utilizes distinct symbol naming conventions across product lines. `BinanceAdapter` normalizes exchange-specific tickers into uniform `InstrumentId` representations:

| PHIXUM Unified `InstrumentId` | Product Line | Binance Exchange Symbol | Target Base URL |
| :--- | :--- | :--- | :--- |
| `BTCUSDT` | Spot Market | `BTCUSDT` | `https://api.binance.com` |
| `BTC-PERP` | USD-M Linear Perpetual | `BTCUSDT` | `https://fapi.binance.com` |
| `BTC-USD-PERP` | COIN-M Inverse Perpetual | `BTCUSD_PERP` | `https://dapi.binance.com` |
| `BTC-65000-C-260816` | European Option Call | `BTC-260816-65000-C` | `https://eapi.binance.com` |

---

## 3. Detailed Request Signing & Header Construction

Every authenticated REST call to Binance requires a millisecond UNIX timestamp and an HMAC-SHA256 signature calculated over the query string:

$$\text{Signature} = \text{HMAC-SHA256}(\text{SecretKey}, \text{QueryString})$$

```rust
use phixum_adapters::VenueCredentials;
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

// 1. Configure credentials
let creds = VenueCredentials::new("BINANCE_API_KEY", "BINANCE_API_SECRET");

// 2. Instantiate adapter in testnet mode
let mut adapter = phixum_adapters::BinanceAdapter::new(creds, true);

// 3. Construct 1.0 BTC Limit Order @ $65,000.00
let order = OrderRequest::limit(
    InstrumentId::new("BTCUSDT".to_string()),
    OrderSide::Buy,
    1.0,
    65000.0,
    1,
);

// 4. Asynchronously route order to Binance
let result = adapter.submit_order(&order).await;
assert!(result.is_ok());
```

---

## 4. Market Data Streams & Depth Normalization

`BinanceAdapter` automatically parses JSON stream frames and converts them into zero-copy `MarketDataTick` and `BookLevel` structures:

### A. Trade Stream Payload (`<symbol>@trade`):
```json
{
  "e": "trade",
  "E": 1700000000000,
  "s": "BTCUSDT",
  "t": 12345678,
  "p": "65000.50",
  "q": "0.1500",
  "b": 888888,
  "a": 888889,
  "T": 1700000000000,
  "m": true
}
```
Converted to:
`MarketDataTick { instrument_id: "BTCUSDT", price: 65000.50, bid_price: 65000.0, ask_price: 65001.0, volume: 0.15, timestamp_ns: 1700000000000000000 }`

### B. Order Book Depth Stream (`<symbol>@depth@100ms`):
- Inserts new non-zero price levels into the internal sorted `OrderBookL2` B-Tree.
- Removes price levels when size is `0.0`.
- Recalculates top-of-book Best Bid and Offer (BBO) in $< 50\text{ ns}$.

---

## 5. Failure Modes, Rate Limits & Reconnection Protocols

| Error Scenario | Binance Status Code | Engine Recovery Mechanism |
| :--- | :---: | :--- |
| **Rate Limit Warning** | HTTP `429 Too Many Requests` | Immediate backpressure; pauses non-critical orders for `retry-after` seconds. |
| **IP Ban Trigger** | HTTP `418 IP Banned` | Critical supervisor alert; fail-fast failover to secondary proxy gateway. |
| **Socket Disconnection** | WSS EOF / TCP RST | Exponential backoff reconnect: $100\text{ms} \to 200\text{ms} \to 400\text{ms} \to \dots \to 5000\text{ms}$. |
| **Order Cancel Timeout** | Venue ACK $> 500\text{ms}$ | Emits timeout alarm; registers order in `InflightTracker` for emergency re-cancel. |

---

## 6. Complete Configuration Specification

```toml
[adapters.binance]
api_key = "YOUR_BINANCE_API_KEY"
api_secret = "YOUR_BINANCE_API_SECRET"
is_testnet = false
ws_endpoint = "wss://fstream.binance.com/ws"
rest_endpoint = "https://fapi.binance.com"
max_concurrent_requests = 100
request_timeout_ms = 1000
depth_levels = 20
```
