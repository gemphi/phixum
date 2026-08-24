---
id: adapters
title: Adapters (Execution Nodes)
---

Adapters are active, modular execution nodes in the system tree. They interact with external venues or simulation engines to perform actions on resources.

## Core Adapters

* **`DeribitAdapter`**: The production exchange connector, translating JSON-RPC messages over WebSockets and authenticated HTTP REST feeds.
* **`SandboxExecutionClient`**: The local latency-modeled paper-trading adapter, executing against the `InMemoryMatchingCore`.

## Interface

Every adapter implements the unified `ExchangeAdapter` async trait:

```rust
#[async_trait]
pub trait ExchangeAdapter: Send + Sync {
    async fn connect(&mut self) -> Result<(), AdapterError>;
    async fn place_order(&mut self, order: OrderRequest) -> Result<String, AdapterError>;
    async fn cancel_order(&mut self, client_order_id: &str) -> Result<(), AdapterError>;
}
```
