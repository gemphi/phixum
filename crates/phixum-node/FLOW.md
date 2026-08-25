# `phixum-node` - Runtime Execution Pipeline & Event Flow (`FLOW.md`)

This document provides a detailed, step-by-step transaction lifecycle and thread concurrency flow for the single-binary `phixum-node` market making daemon.

---

## 1. High-Frequency Continuous Quoting & Rayon Reduction Pipeline

```
           [ High-Resolution 20Hz Interval Timer Tick ]
                                │
                                ▼
  +-------------------------------------------------------------+
  | Step 1: Capture Underlying Spot Price Snapshot              |
  | • Ingress latest BBO from MarketDataFeed (e.g., $65,000)    |
  | • Zero-allocation memory read on Thread Core 1              |
  +-------------------------------------------------------------+
                                │
                                ▼
  +-------------------------------------------------------------+
  | Step 2: Multi-Core Rayon Greeks Reduction (Cross-Strike)    |
  | • Spawn parallel chunks across available worker cores       |
  | • Compute d1, d2, Call/Put Price, Delta, Gamma, Vega, Volga |
  | • Aggregate Portfolio Greeks in 0.060 ms (10,000 strikes)   |
  | • Atomic pointer store: ArcSwap::store(portfolio_greeks)    |
  +-------------------------------------------------------------+
                                │
                                ▼
  +-------------------------------------------------------------+
  | Step 3: Analytical Quote Generation (QuoteEngine)           |
  | • Avellaneda-Stoikov Inventory Skew: P_res = P_mid - q*gamma|
  | • Volatility Smile & Skew Calibration (OTM Put Premium)     |
  | • Construct OrderRequests: 2-Sided Bids & Asks per Strike   |
  +-------------------------------------------------------------+
                                │
                                ▼
  +-------------------------------------------------------------+
  | Step 4: Pre-Trade Risk Gatekeeper Validation (RiskGateway)  |
  | • Check 1: Order Notional <= MaxOrderNotional ($500,000)    |
  | • Check 2: Cumulative Instrument Position <= MaxExposure    |
  | • Check 3: Linear Collateral Token: CollateralResource      |
  +-------------------------------------------------------------+
                                │
                 +--------------┴--------------+
                 │                             │
          [ Risk Approved ]             [ Risk Rejected ]
                 │                             │
                 ▼                             ▼
  +-----------------------------+ +-----------------------------+
  | Step 5A: Route to Exchange  | | Step 5B: Emit Rejection Log |
  | • Fast-path JSON-RPC frame  | | • Record RiskRejectionReason|
  | • Client Order ID generation| | • Return Collateral to Pool |
  | • Transmit via WebSocket    | | • Yield to Next Loop Cycle  |
  +-----------------------------+ +-----------------------------+
                 │
                 ▼
  +-------------------------------------------------------------+
  | Step 6: 3-Phase Write-Ahead Log (WalBuffer) Audit Commit    |
  | • Append binary audit record to lock-free memory ring buffer|
  | • Asynchronous background flush to persistent WAL disk      |
  +-------------------------------------------------------------+
                                │
                                ▼
  +-------------------------------------------------------------+
  | Step 7: Telemetry & Health Telemetry Reporting (2s Interval)|
  | • Quotes/sec Rate, Portfolio Delta, Gamma, Vega, Inflight Q |
  +-------------------------------------------------------------+
```

---

## 2. In-Flight Order Management & Fill Event Cycle

```
   [ Remote Exchange WebSocket Ingress (Thread Core 0) ]
                            │
                            │  1. Ingress JSON-RPC Execution Report
                            ▼
   +----------------------------------------------------+
   | Step 1: Parse & Validate Execution Report Frame    |
   | • InstrumentId: BTC-65000-C                        |
   | • Execution Status: FILLED                         |
   | • Executed Price: $2,000.0, Executed Qty: 2.5 BTC  |
   +----------------------------------------------------+
                            │
                            │  2. Dispatch FillEvent to SPSC Channel
                            ▼
   +----------------------------------------------------+
   | Step 2: Position Ledger & Cash Accounting          |
   | • PositionTracker: Update Net Quantity & Cost Basis|
   | • Calculate Realized PnL / Side-Flip Transitions  |
   | • Account: Deposit/Withdraw Realized Margin Cash   |
   +----------------------------------------------------+
                            │
                            │  3. Release In-Flight Lock
                            ▼
   +----------------------------------------------------+
   | Step 3: Risk Gateway Collateral Finalization       |
   | • InflightTracker: Remove ClientOrderId Nonce      |
   | • Consume Linear CollateralResource into Position  |
   +----------------------------------------------------+
```

---

## 3. Graceful Shutdown & Resource Deallocation Protocol

```
   [ User or Operating System Interrupt: SIGINT / SIGTERM ]
                            │
                            ▼
   +----------------------------------------------------+
   | Step 1: Broadcast Shutdown Watch Signal            |
   | • shutdown_tx.send(true)                           |
   +----------------------------------------------------+
                            │
                            ▼
   +----------------------------------------------------+
   | Step 2: Immediate Quoting Loop Break               |
   | • Cease generation of new quotes immediately       |
   | • Invalidate all in-flight limit orders            |
   +----------------------------------------------------+
                            │
                            ▼
   +----------------------------------------------------+
   | Step 3: Write-Ahead Log Flush                      |
   | • Force sync buffered WAL records to disk storage  |
   | • Clear memory ring buffers cleanly                |
   +----------------------------------------------------+
                            │
                            ▼
   +----------------------------------------------------+
   | Step 4: Deallocate Linear Collateral Resources     |
   | • Re-deposit all locked collateral into master pool|
   | • Assert zero active leaked tokens                 |
   +----------------------------------------------------+
                            │
                            ▼
   [ Process Exits Cleanly with Status Code 0 ]
```
