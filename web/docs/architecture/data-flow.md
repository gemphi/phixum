---
id: data-flow
title: Market Data & Execution Pipeline
sidebar_position: 3
---

# Market Data & Execution Pipeline

The Phixum data pipeline processes Level 2 (Order Book Delta) and Level 3 (Market by Order) feeds from crypto derivatives exchanges (e.g., Deribit, OKX, Binance) and institutional FIX engines with sub-microsecond latency.

```mermaid
%%{init: {'theme': 'base', 'themeVariables': {'background': 'transparent', 'mainBkg': 'transparent', 'nodeBorder': '#38bdf8', 'clusterBkg': 'transparent', 'clusterBorder': '#475569', 'lineColor': '#818cf8', 'textColor': '#f8fafc', 'primaryTextColor': '#f8fafc', 'nodeTextColor': '#f8fafc', 'edgeLabelBackground': '#0f172a'}}}%%
sequenceDiagram
    autonumber
    participant Feed as WebSocket Feed Handler
    participant Ring as Bounded Zero-Copy RingBuffer
    participant Book as L2 OrderBook Kernel
    participant Surf as SVI / SABR Vol Surface
    participant Risk as Move Collateral Risk Gateway
    participant DMA as Direct Market Access Outbox

    Feed->>Ring: Push Raw Binary Market Frame
    Ring->>Book: Zero-Copy Deserialization
    Book->>Surf: Stream Best Bid/Ask & Depth Delta
    Surf->>Surf: Calibrate Real-time IV Smile
    Surf->>Risk: Feed Derived Delta / Gamma / Vega
    Risk->>DMA: Authorize Signed Mass-Quote Cancellation & Re-quote
```

---

## 1. Zero-Copy Ingestion & Ring Buffers

Market data packets are parsed directly into pre-allocated memory buffers using zero-copy deserialization (`rkyv` / `simd-json`). 

- **Pre-Allocated Memory Arenas**: Zero heap allocations (`malloc`/`free`) on the hot quoting path.
- **Bounded SPSC / MPMC Queues**: Thread-to-thread message passing utilizes lockless ring buffers (`crossbeam-channel` / `flume`).
- **Heartbeat & Sequence Validation**: Sequence gaps trigger automated recovery snapshots without stalling the quote generation engine.

---

## 2. Write-Ahead Logging (WAL) & Deterministic Replay

Following the NautilusTrader and Diem high-assurance patterns, all state modifications are appended to a high-speed write-ahead log (WAL) using memory-mapped files (`memmap2`):

- **Sub-Microsecond Persistence**: Log writes occur asynchronously via a dedicated persistence worker.
- **Deterministic Backtesting**: Production WAL traces can be replayed in tick-for-tick historical backtests with 100% fidelity.
