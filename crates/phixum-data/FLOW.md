# `phixum-data` Market Data Flow (`FLOW.md`)

Pictorial architecture and data flow for L2/L3 order book maintenance and bar aggregation.

---

## 1. L2 Depth Ingress Pipeline

```
           [ Exchange WebSocket Tick Stream ]
                          │
                          │  (Price, Size, Side)
                          ▼
            +----------------------------+
            |    Parse & Validate Tick   |
            +----------------------------+
                          │
            +-------------┴-------------+
            |                           |
     [ Size > 0.0 ]              [ Size == 0.0 ]
            |                           |
            ▼                           ▼
  +--------------------+      +--------------------+
  |  Insert / Update   |      |   Delete Price     |
  |  BTreeMap Level    |      |   Level from Book  |
  +--------------------+      +--------------------+
            |                           |
            +-------------┬-------------+
                          │
                          ▼
            +----------------------------+
            |   Recalculate Top-of-Book  |
            |   • Best Bid & Best Ask    |
            |   • Spread & Mid-Price     |
            +----------------------------+
                          │
                          │  Zero-Allocation Broadcast
                          ▼
            [ Strategy / Quoting Hot Path ]
```

---

## 2. Stateful Bar Aggregator Pipeline

```
              [ Streaming Raw Trades / Ticks ]
                             │
                             ▼
               +---------------------------+
               |   Check Threshold Trigger |
               +---------------------------+
                             │
         +-------------------+-------------------+
         |                   |                   |
   [ Time Elapsed ]    [ Tick Count Hit ]  [ Volume Target ]
   (e.g., 1m / 1h)     (e.g., 1000 ticks)  (e.g., 50 BTC)
         |                   |                   |
         +-------------------+-------------------+
                             │
                             ▼
               +---------------------------+
               |   Seal Completed Bar      |
               |   Open | High | Low       |
               |   Close | Volume | Time   |
               +---------------------------+
                             │
                             │  Emit Bar Event
                             ▼
               [ Quantitative Strategy Engine ]
```
