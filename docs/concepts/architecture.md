# System Architecture & Concurrency Model

PHIXUM is engineered as an ultra-low-latency, zero-allocation single-binary trading engine. It combines dedicated CPU core pinning, lock-free SPSC channels, and multi-core Rayon parallel reductions to guarantee deterministic sub-microsecond options quoting.

---

## 1. Concurrency Topology & Thread Mapping

To eliminate thread contention and context-switching overhead, PHIXUM assigns specialized workloads to dedicated OS threads pinned to specific physical CPU cores:

```
   [ Network Ingress Socket ] ──── Thread Core 0 ────> [ Fast Ingress Task ]
                                                            │
                                                            │ (SPSC Channel Cap=4096)
                                                            ▼
   [ 20Hz Interval Clock ]    ──── Thread Core 1 ────> [ QuoteEngine & Risk ]
                                                            │
                                                            │ (Rayon Reduction)
                                                            ▼
   [ Multi-Core Rayon Pool ]  ──── Cores 2..N   ────> [ Parallel Greeks Pool ]
                                                            │
                                                            │ (ArcSwap Atomic Pointer)
                                                            ▼
   [ Audit & Persistence ]   ──── Background    ────> [ 3-Phase WAL Buffer ]
```

### Dedicated Core Workloads:
1. **Core 0 (Network Ingress & Socket Parsing)**:
   - Polls the exchange WebSocket connection.
   - Deserializes JSON-RPC frames into strongly typed domain events (`MarketDataTick`, `FillEvent`).
   - Enqueues events into a lock-free bounded SPSC channel (Capacity: 4,096).
2. **Core 1 (Quoting & Risk Gateway Engine)**:
   - Governed by a high-resolution 20Hz - 1000Hz interval timer.
   - Loads underlying spot price and executes pre-trade linear risk validation.
   - Constructs and dispatches two-sided limit orders (`OrderRequest`).
3. **Cores 2..N (Rayon Parallel Greeks Reduction Pool)**:
   - Computes Black-Scholes Greeks across the full multi-strike option chain in parallel.
   - Performs lock-free atomic pointer swap (`ArcSwap::store`) to make latest Greeks immediately readable by the Risk Gateway.
4. **Background Worker (Audit & WAL Disk Persistence)**:
   - Drains the append-only ring buffer (`WalBuffer`) to persistent disk storage asynchronously.

---

## 2. Lock-Free Priority SPSC Channel Pipeline

The PHIXUM `EventBus` enforces strict priority ordering across all messages traversing threads:

```
   [ Inbound Events: MarketDataTick, FillEvent, GreeksUpdate, Telemetry ]
                                     │
                                     ▼
   +--------------------------------------------------------------------+
   | Step 1: Ingress into Lock-Free Priority Queue                      |
   +--------------------------------------------------------------------+
                                     │
         +---------------------------+---------------------------+
         |                           |                           |
         ▼                           ▼                           ▼
  +--------------+            +--------------+            +--------------+
  |  Priority 0  |            |  Priority 1  |            |  Priority 2  |
  | High Priority|            | Standard Quoting|         | Background   |
  | • Venue Fills|            | • Spot Updates  |         | • WAL Flush  |
  | • Risk Alerts|            | • Quote Ticks   |         | • Telemetry  |
  +--------------+            +--------------+            +--------------+
         │                           │                           │
         ▼                           ▼                           ▼
  [ Thread Core 0 ]           [ Thread Core 1 ]           [ Worker Pool ]
  (Fast Ingress)              (Quoting Engine)            (Disk I/O)
```

---

## 3. Infallible Lock Architecture (Diem Safety Model)

In standard Rust systems, when a thread panics while holding a `Mutex`, the lock becomes poisoned. Catching and ignoring poison errors can propagate corrupted margin states across threads.

PHIXUM incorporates `InfallibleMutex<T>` and `InfallibleRwLock<T>`:
- **Instantaneous Fail-Fast**: Detects poison flags and immediately panics the process, preventing dirty state propagation.
- **Zero Runtime Overhead**: Eliminates `unwrap()` checks on normal execution hot paths.
