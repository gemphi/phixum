# Order Matching & Lifecycle Steps (`STEP.md`)

This document outlines the sequential steps executed by the `phixum-execution` module to manage orders and perform local matching.

---

## 1. Local Order Matching Pipeline

Every limit order processed by the `InMemoryMatchingCore` executes a strict matching sequence:

```
[Order Ingest] ➔ [1. Index Check] ➔ [2. Spread Cross Check] ➔ [3. BTreeMap Walk] ➔ [4. Emit Trades] ➔ [5. Insert Leftover]
```

1. **Fast Index Registration**: Register the client order ID in the central `order_index` map to support $O(1)$ cancellations.
2. **Spread Crossing Check**: Determine if the order crosses the spread (Buy price $\ge$ Best Ask, or Sell price $\le$ Best Bid). If not crossing, immediately insert it as a resting order.
3. **Price Level Walk (BTreeMap)**: If crossing, walk opposing price levels in the `BTreeMap` (ascending order for asks, descending for bids).
4. **Consume Resting Volumes (`SmallVec`)**: For each price level, walk the bucket of resting orders (`SmallVec<[RestingOrder; 4]>`), generating trade execution updates.
5. **Trade Finalization**: Decrement the remaining quantity of the incoming order. If fully filled, exit. If partially filled, insert the remaining portion as a resting order in the book.

---

## 2. Remote Synchronization Steps

For orders routed to live exchanges (via `phixum-deribit`):

1. **Gateway Ingestion**: The `OrderManager` captures the request, registers a local `Pending` state, and locks the linear margin.
2. **Venue Submission**: The exchange client submits the order via JSON-RPC.
3. **Execution Ack**: Capture the exchange acknowledgement, transitioning the state to `Open`.
4. **Fill Reconciliation**: Match incoming private WebSocket fills, update positions, and release collateral back to the pool.
