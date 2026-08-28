---
id: concurrency
title: Concurrency & Lock-Free Architecture
sidebar_position: 2
---

# Concurrency & Lock-Free Architecture

High-frequency options market-making requires executing sub-microsecond quote recalculations without lock contention on the hot path. **Phixum** synthesizes concurrency patterns from **NautilusTrader** (lockless actor message passing) and **Diem** (Block-STM speculative parallel execution and linear state resources).

```mermaid
%%{init: {'theme': 'base', 'themeVariables': {'background': 'transparent', 'mainBkg': 'transparent', 'nodeBorder': '#38bdf8', 'clusterBkg': 'transparent', 'clusterBorder': '#475569', 'lineColor': '#818cf8', 'textColor': '#f8fafc', 'primaryTextColor': '#f8fafc', 'nodeTextColor': '#f8fafc', 'edgeLabelBackground': '#0f172a'}}}%%
graph TB
    subgraph Ingestion ["Ingestion (Tokio Async Loop)"]
        WS[WebSocket Ingress]
        RingBuf[Bounded Lockless RingBuffer]
    end

    subgraph Memory ["Lock-Free Shared State"]
        ArcPtr[ArcSwap Atomic State Pointer]
        ChainSnap[Immutable Option Chain Snapshot]
    end

    subgraph Compute ["Quantitative Compute Pool (Rayon / Block-STM)"]
        Worker1[Worker Core 1: IV Solver]
        Worker2[Worker Core 2: Forward Greeks]
        WorkerN[Worker Core N: Surface Calibration]
    end

    subgraph Output ["Execution & Dispatch"]
        QuoteGen[Quote Engine]
        OrderRouter[DMA Outbox]
    end

    WS --> RingBuf
    RingBuf --> ArcPtr
    ArcPtr --> ChainSnap
    ChainSnap --> Worker1 & Worker2 & WorkerN
    Worker1 & Worker2 & WorkerN --> QuoteGen
    QuoteGen --> OrderRouter
```

---

## 1. Lock-Free Atomic State Swaps (`ArcSwap`)

On the hot path, strategy engines and risk monitors constantly query the current option chain surface and risk parameters. Mutexes create thread contention and non-deterministic tail latency (p99/p99.9). 

Phixum uses `arc_swap::ArcSwap` for atomic, wait-free pointer updates:

```rust
use arc_swap::ArcSwap;
use std::sync::Arc;

pub struct OptionChainState {
    pub spot_price: f64,
    pub volatility_surface: Arc<VolatilitySurface>,
    pub open_orders: Vec<LiveOrder>,
}

pub struct MarketContext {
    // Atomic pointer swap allows infinite concurrent readers with zero contention
    state: ArcSwap<OptionChainState>,
}

impl MarketContext {
    #[inline(always)]
    pub fn load_snapshot(&self) -> Arc<OptionChainState> {
        self.state.load_full()
    }

    pub fn publish_update(&self, new_state: OptionChainState) {
        self.state.store(Arc::new(new_state));
    }
}
```

---

## 2. Block-STM Multi-Version Parallel Execution

Inspired by the **Diem** blockchain transaction engine, Phixum executes batch Greeks recalculations and multi-leg risk reductions using **Block-STM (Software Transactional Memory)**:

1. **Speculative Parallel Execution**: All portfolio positions evaluate risk invariants concurrently without acquiring pessimistic write locks.
2. **Read/Write Version Tracking**: Multi-version data structures track memory dependencies across assets.
3. **Conflict Detection & Rollback**: If a spot price shift invalidates a parallel portfolio reduction, only the affected derivative contracts are re-evaluated.

---

## 3. Dedicated Compute vs I/O Thread Partitioning

To avoid event loop starvation:
- **Network & I/O Threads**: Dedicated `tokio` runtime configured with pinned CPU cores for low-latency network packet handling.
- **Compute Pool**: Pinned `rayon` thread pools executing SIMD-vectorized Black-Scholes formulas, Dupire local volatility PDE steps, and automatic differentiation.
- **Cache-Line Alignment**: Critical structs enforce `#[repr(align(64))]` to eliminate false sharing across CPU L1/L2 caches.
