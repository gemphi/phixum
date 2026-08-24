# `phixum-adapters`

Unified multi-venue execution, REST client, and WebSocket market data adapters for centralized and decentralized exchanges.

---

## Overview

`phixum-adapters` provides uniform connectivity across 9 major cryptocurrency exchanges, derivatives venues, and traditional brokerages. All adapters implement the common `ExchangeAdapter`, `OrderRouter`, and `MarketDataFeed` traits.

```
       +---------------------------------------------+
       |         PHIXUM Strategy / Order Router      |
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

## Supported Venues & Capabilities

| Venue | Module | REST Orders | WebSocket Trades | WebSocket Depth L2 | Testnet Supported |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **Binance** | `binance` | ✅ | ✅ | ✅ | ✅ |
| **Bybit** | `bybit` | ✅ | ✅ | ✅ | ✅ |
| **OKX** | `okx` | ✅ | ✅ | ✅ | ✅ |
| **Hyperliquid** | `hyperliquid` | ✅ | ✅ | ✅ | ✅ |
| **Coinbase** | `coinbase` | ✅ | ✅ | ✅ | ✅ |
| **Kraken** | `kraken` | ✅ | ✅ | ✅ | ✅ |
| **BitMEX** | `bitmex` | ✅ | ✅ | ✅ | ✅ |
| **Interactive Brokers** | `ibkr` | ✅ | ✅ | ✅ | ✅ |
| **Polymarket** | `polymarket` | ✅ | ✅ | ✅ | ✅ |

---

## Module Organization

```
phixum-adapters
├── Cargo.toml
├── README.md
├── FLOW.md
└── src
    ├── lib.rs          # Adapter exports and test harness
    ├── traits.rs       # ExchangeAdapter and OrderRouter traits
    ├── binance.rs      # Binance Spot/Futures/Options connector
    ├── bybit.rs        # Bybit Unified Account connector
    ├── okx.rs          # OKX v5 API connector
    ├── hyperliquid.rs  # Hyperliquid DEX connector
    ├── coinbase.rs     # Coinbase Advanced Trade connector
    ├── kraken.rs       # Kraken Futures/Spot connector
    ├── bitmex.rs       # BitMEX XBT connector
    ├── ibkr.rs         # Interactive Brokers TWS socket connector
    └── polymarket.rs   # Polymarket prediction market connector
```
