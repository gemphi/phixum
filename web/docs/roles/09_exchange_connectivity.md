# Role 09: Exchange Connectivity Specialist

## 1. Executive Mandate

The **Exchange Connectivity Specialist** builds resilient, high-throughput gateway adapters for crypto derivatives and options venues (Deribit, OKX, Binance), managing WebSocket order feeds, REST endpoints, and automated session recovery.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 06: Exchange Adapters & Gateways     │ ◄── [Deribit / OKX Gateway Client]
              └───────────────────────┬──────────────────────┘
                                      │ (Normalized Messages)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 02: Zero-Lock Event Bus              │
              └───────────────────────┬──────────────────────┘
                                      │ (Dispatched Order Events)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 14: Execution & Order Management     │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Normalized Gateway Protocol**: Translates exchange-specific JSON-RPC and WebSocket schemas into strongly typed `OrderRequest` and `FillEvent` structures.
- **Heartbeat & Reconnection Supervision**: Exponential backoff reconnection with state resynchronization upon network partition.
- **Rate-Limit Throttling**: Token-bucket algorithm preventing venue-level IP bans and request rate violations.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Deribit Client** | `DeribitHttpClient` | `phixum-deribit` | Non-blocking HTTP and WebSocket protocol driver |
| **Exchange Adapter** | `ExchangeAdapter` | `phixum-adapters` | Generic trait interface for standardized venue connectivity |
| **Order Serialization** | `OrderRequest` | `phixum-model` | Universal order representation across venues |
