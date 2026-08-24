# Multi-Venue Exchange Adapters Architecture

`phixum-adapters` provides unified market data and execution connectors across 10 cryptocurrency exchanges, derivatives venues, on-chain DEXs, and traditional brokerages.

---

## 1. Unified Trait Hierarchy

```
       +---------------------------------------------+
       |             PHIXUM Strategy / Router        |
       +---------------------------------------------+
                              │
                              ▼
       +---------------------------------------------+
       |           ExchangeAdapter Unified Trait     |
       +---------------------------------------------+
                              │
         +--------------------+--------------------+
         |                    |                    |
         ▼                    ▼                    ▼
   [ Binance ]           [ Bybit ]            [ OKX ]
   Spot/Futures/Options  UTA Linear/Options   v5 Unified API
         │                    │                    │
         +--------------------+--------------------+
         |                    |                    |
         ▼                    ▼                    ▼
   [ Hyperliquid ]       [ Coinbase ]         [ Kraken ]
   L1/L2 On-Chain DEX    Advanced Trade       Futures & Spot
         │                    │                    │
         +--------------------+--------------------+
         |                    |                    |
         ▼                    ▼                    ▼
   [ BitMEX ]            [ IBKR ]             [ Polymarket ]
   XBT Swaps/Perps       TWS Socket API       Prediction Markets
```

---

## 2. Core Adapter Interfaces

All adapters implement:
1. **`OrderRouter`**:
   - `submit_order(&mut self, order: &OrderRequest) -> Result<String, String>`
   - `cancel_order(&mut self, instrument_id: &InstrumentId, order_id: &str) -> Result<(), String>`
2. **`MarketDataFeed`**:
   - `subscribe_trades(&mut self, instrument_id: &InstrumentId) -> Result<(), String>`
   - `subscribe_orderbook(&mut self, instrument_id: &InstrumentId) -> Result<(), String>`
3. **`ExchangeAdapter`**:
   - `venue_name(&self) -> &str`
   - `is_testnet(&self) -> bool`
   - `format_symbol(&self, instrument_id: &InstrumentId) -> String`

---

## 3. Venue Summary Matrix

| Venue | Module | REST Execution | WebSocket Feeds | Testnet / Sandbox |
| :--- | :--- | :---: | :---: | :---: |
| **Binance** | `binance` | ✅ | ✅ | ✅ |
| **Bybit** | `bybit` | ✅ | ✅ | ✅ |
| **OKX** | `okx` | ✅ | ✅ | ✅ |
| **Hyperliquid** | `hyperliquid` | ✅ | ✅ | ✅ |
| **Coinbase** | `coinbase` | ✅ | ✅ | ✅ |
| **Kraken** | `kraken` | ✅ | ✅ | ✅ |
| **BitMEX** | `bitmex` | ✅ | ✅ | ✅ |
| **Interactive Brokers** | `ibkr` | ✅ | ✅ | ✅ |
| **Polymarket** | `polymarket` | ✅ | ✅ | ✅ |
| **Deribit** | `phixum-deribit` | ✅ | ✅ | ✅ |
