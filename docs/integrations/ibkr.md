# Interactive Brokers (IBKR) Native Socket Integration Guide

`phixum-adapters::ibkr` provides direct asynchronous TCP socket connectivity to **Interactive Brokers Trader Workstation (TWS)** and **IB Gateway**.

---

## 1. Architectural Topology

```
       +-------------------------------------------------------+
       |             PHIXUM Strategy / Router Engine           |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |                   IbkrAdapter Gateway                 |
       |                                                       |
       |  • Native Asynchronous TCP Socket Framing Protocol    |
       |  • TWS Contract Specification Builder (ConId, Symbol) |
       |  • Global Asset Multiplexer (Equities, FX, Options)   |
       +-------------------------------------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |       IB Gateway / Trader Workstation (TWS)           |
       |  • Host: 127.0.0.1 (Local) or Remote Gateway          |
       |  • Ports: 7496 (Live TWS), 7497 (Paper TWS)           |
       |  • Ports: 4001 (Live Gateway), 4002 (Paper Gateway)   |
       +-------------------------------------------------------+
```

---

## 2. Multi-Asset Contract Normalization

| Asset Class | Instrument Identifier | IBKR Contract Type | Exchange |
| :--- | :--- | :--- | :--- |
| **Equities** | `AAPL`, `NVDA`, `SPY` | `STK` | `SMART` / `NASDAQ` |
| **FX Spot** | `EUR/USD`, `GBP/USD` | `CASH` | `IDEALPRO` |
| **Index Futures** | `ES-FUT`, `NQ-FUT` | `FUT` | `CME` |
| **Equity Options**| `SPY-550-C-260816` | `OPT` | `SMART` |

---

## 3. TCP Socket Protocol & Message Framing

All communication utilizes the native IBKR binary length-prefixed protocol:

```rust
use phixum_adapters::VenueCredentials;
use phixum_model::{InstrumentId, OrderRequest, OrderSide};

// Configure local TWS / Gateway connection
let creds = VenueCredentials::new("ibkr-user", "ibkr-pass");
let mut adapter = phixum_adapters::IbkrAdapter::new(creds, true, "127.0.0.1".to_string(), 7497);

let order = OrderRequest::limit(
    InstrumentId::new("AAPL".to_string()),
    OrderSide::Buy,
    100.0,
    220.50,
    1,
);

let order_id = adapter.submit_order(&order).await;
println!("IBKR Routed Order: {:?}", order_id);
```

---

## 4. Complete Configuration Specification

```toml
[adapters.ibkr]
host = "127.0.0.1"
port = 7497
client_id = 1
is_testnet = true
max_concurrent_requests = 50
request_timeout_ms = 2000
```

---

## 5. Related Documentation & Guides

- [Multi-Venue Exchange Adapters Architecture](../concepts/adapters.md)
- [Portfolio Ledger & Margining](../concepts/portfolio.md)
- [Historical Simulation & Backtesting](../concepts/backtesting.md)
