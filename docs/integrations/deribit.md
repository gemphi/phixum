# Deribit European Options & Perpetuals Integration Guide

`phixum-deribit` provides ultra-low-latency JSON-RPC 2.0 WebSocket connectivity, continuous option chain synchronization, and automated Greeks estimation for **Deribit BTC, ETH, and SOL European Options & Perpetuals**.

---

## 1. Architectural Topology

```
       +-------------------------------------------------------+
       |             PHIXUM Strategy / Router Engine           |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |                 DeribitAdapter Gateway                |
       |                                                       |
       |  • JSON-RPC 2.0 Async Client (Single TCP Connection)  |
       |  • Option Chain Matrix Parser (All Expiries & Strikes)|
       |  • Dynamic 30-Second Heartbeat & Auto-Reconnect Engine|
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |                  Deribit WSS Endpoint                 |
       |  • Production: wss://www.deribit.com/ws/api/v2        |
       |  • Testnet: wss://test.deribit.com/ws/api/v2          |
       |  • Public: ticker.{instrument_name}.raw               |
       |  • Private: user.orders.{instrument_name}.raw         |
       +-------------------------------------------------------+
```

---

## 2. Option Instrument Specification & Naming Convention

Deribit formats option instruments as `CURRENCY-EXPIRY-STRIKE-TYPE`:

| Instrument Format | Asset | Expiry Date | Strike Price | Option Type |
| :--- | :--- | :--- | :--- | :--- |
| `BTC-27SEP24-65000-C` | Bitcoin (`BTC`) | 27 Sep 2024 (08:00 UTC) | `$65,000` | European Call |
| `BTC-27SEP24-60000-P` | Bitcoin (`BTC`) | 27 Sep 2024 (08:00 UTC) | `$60,000` | European Put |
| `BTC-PERPETUAL` | Bitcoin (`BTC`) | Inverse Perpetual | Linear Index | Inverse Contract |

---

## 3. JSON-RPC 2.0 Authentication & Order Entry

Authentication occurs over the persistent WebSocket via `public/auth`:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "public/auth",
  "params": {
    "grant_type": "client_credentials",
    "client_id": "YOUR_CLIENT_ID",
    "client_secret": "YOUR_CLIENT_SECRET"
  }
}
```

Placing a limit order via `private/buy`:

```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "private/buy",
  "params": {
    "instrument_name": "BTC-27SEP24-65000-C",
    "amount": 10.0,
    "type": "limit",
    "price": 0.0650,
    "post_only": true
  }
}
```

---

## 4. Complete Configuration Specification

```toml
[adapters.deribit]
client_id = "YOUR_CLIENT_ID"
client_secret = "YOUR_CLIENT_SECRET"
is_testnet = true
ws_endpoint = "wss://test.deribit.com/ws/api/v2"
rest_endpoint = "https://test.deribit.com/api/v2"
max_concurrent_requests = 100
request_timeout_ms = 1000
heartbeat_interval_sec = 30
```

---

## 5. Related Documentation & Guides

- [Black-Scholes & Greeks Analytics](../concepts/greeks.md)
- [Building a Delta-Neutral Options Market Maker](../tutorials/delta_neutral_quoter.md)
- [Pre-Trade Risk Gateway & Collateral Controls](../concepts/risk.md)
