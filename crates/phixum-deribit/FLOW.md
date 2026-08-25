# Socket Message & Packet Flow (`FLOW.md`)

This document maps the flow of raw TCP packets, parsed JSON-RPC messages, and execution events through the Deribit client.

---

## 1. Network Packet Flow Shape

The network layer acts as the high-throughput bridge connecting external market feeds with our event routing threads:

```
                      [Deribit Exchange Gateway]
                                  │
                                  ▼ (Encrypted TLS TCP Packets)
                       [tokio-native-tls Stream]
                                  │
                                  ▼ (Decrypted WebSocket Frames)
                       [tokio-tungstenite Loop]
                                  │
                                  ▼ (JSON-RPC v2 Payload)
                        [Serde Deserializer]
                                  │
                                  ▼ (PrioritisedItem Map)
                     [SPSC High-Priority Queue]
                                  │
                                  ▼
                         [EventBus Router]
```

---

## 2. In-Depth Component Interactions

* **Thread-Isolated Loop**: The WebSocket reader loop runs isolated on its pinned execution core. It streams data continuously and bypasses general runtime thread pools, ensuring immediate packet ingestion.
* **Auto-Reconnection**: If TCP connections drop, the stream runner halts execution, enters a backoff retry state, recreates the TLS session, and automatically re-subscribes to all active channels upon recovery.
