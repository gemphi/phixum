# `phixum-adapters` Transaction & Market Data Flow (`FLOW.md`)

Pictorial architecture and message flow for multi-venue order execution and market data ingress.

---

## 1. Multi-Venue Order Routing Flow

```
   [ Strategy / Router ]
            │
            │  1. submit_order(OrderRequest)
            ▼
   +-------------------------------------+
   |      ExchangeAdapter Gateway        |
   +-------------------------------------+
            │
            │  2. Sign with API Key / Nonce
            ▼
   +-------------------------------------+
   |       HMAC / Ed25519 Signer         |
   +-------------------------------------+
            │
            │  3. HTTPS POST / WS Fast Path
            ▼
   [ Remote Exchange / DEX (Binance / Hyperliquid) ]
            │
            │  4. HTTP 200 / ACK (venue_order_id)
            ▼
   +-------------------------------------+
   |     Write-Ahead Log (WalBuffer)     |
   +-------------------------------------+
            │
            │  5. Fill Execution Report
            ▼
   [ Strategy Position Ledger (FillEvent) ]
```

---

## 2. Market Data Ingress & Reconnect Flow

```
      +-----------------------------------------+
      |        Initialize WebSocket Client      |
      +-----------------------------------------+
                           │
                           ▼
      +-----------------------------------------+
      |       Connect to Venue WSS Endpoint     |
      +-----------------------------------------+
                           │
                           ▼
      +-----------------------------------------+
      |  Subscribe Trades & OrderBook L2 Depth  |
      +-----------------------------------------+
                           │
                           ▼
          . - - - - - - - - - - - - - - - - .
         '      Active Streaming Loop        '
         '                                   '
         '    [ Ingress Frame (JSON-RPC) ]   '
         '                 │                 '
         '                 ▼                 '
         '    +-------------------------+    '
         '    | Normalize to MarketTick |    '
         '    +-------------------------+    '
         '                 │                 '
         '                 ▼                 '
         '    [ Fanout to EventBus SPSC ]    '
          . - - - - - - - - - - - - - - - - .
                           │
                           │  (Heartbeat Timeout / Disconnect)
                           ▼
      +-----------------------------------------+
      |  Exponential Backoff (100ms -> 5000ms)  |
      +-----------------------------------------+
                           │
                           +---> (Re-establish Connection)
```
