---
id: deribit
title: Deribit
custom_edit_url: https://github.com/phixum/phixum/edit/latest/crates/phixum-deribit/README.md
---

The deribit component implements the live production-grade exchange connector for the Deribit options exchange over HTTP (REST API v2) and WebSockets.

## Overview

phixum-deribit translates system actions into Deribit-specific JSON-RPC requests and parses incoming feeds:

* **Deribit Adapter** - Implements the async `ExchangeAdapter` trait for live execution.
* **WebSocket Client** - Manages real-time feeds (ticker, order_book, trades, user order changes, user trades) with automatic reconnection.
* **HTTP Client** - REST client for authentication, contract fetching, and account summaries.

## How is this module organized?

```
phixum-deribit/src
├── adapter.rs             # DeribitAdapter implementing ExchangeAdapter
├── http_client.rs         # Authenticated HTTP REST client
├── websocket.rs           # WebSocket event-loop and channel subscriptions
├── config.rs              # URLs and environment configurations
├── data_types.rs          # Deribit-specific JSON-RPC structs
└── lib.rs                 # Re-exports and module initialization
```

## Design Principles

* **Connection Resilience**: The WebSocket client implements exponential backoff reconnection and automatically re-subscribes to all option contracts on recovery.
* **Atomic Authentication**: The HTTP client maintains an access token with a thread-safe mutex and ensures token validity using lock scopes that prevent holding the mutex across asynchronous `.await` boundaries:
  ```rust
  async fn ensure_authenticated(&self) -> Result<(), String> {
      let needs_auth = self.access_token.lock().unwrap().is_none();
      if needs_auth {
          self.authenticate().await
      } else {
          Ok(())
      }
  }
  ```
* **Event Dispatching**: Decodes JSON messages directly into high-fidelity typed events, immediately routing them to the pre-allocated SPSC channel to maintain high throughput.

## Usage

Connecting to the production or testnet environment is driven by configuration:

```rust
let config = DeribitConfig::testnet();
let event_bus = Arc::new(EventBus::new());
let adapter = DeribitAdapter::new(config, event_bus);
```
        
