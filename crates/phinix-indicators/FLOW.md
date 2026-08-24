# `phixum-indicators` Data Flow (`FLOW.md`)

Pictorial architecture and data flow for streaming indicator pipelines.

---

## Streaming Technical & Volatility Pipeline

```mermaid
graph TD
    Tick[Ingress Tick Event: price, volume, ts] --> SMA[SMA Engine: O(1) sum window]
    Tick --> EMA[EMA Engine: alpha smoothing]
    Tick --> RV[Realized Vol: log-return variance]
    Tick --> BB[Bollinger Bands: mean +/- 2 sigma]
    Tick --> RSI[RSI: Up/Down price momentum]
    
    SMA --> Quoter[Quote Engine Skew Adjustment]
    EMA --> Quoter
    RV --> Quoter
    BB --> Quoter
    RSI --> Quoter
```
