---
id: websocket
title: WebSocket Reference
---

WebSocket communication handles incoming ticker feeds:

* **Reconnection**: Automatic reconnect with backoff intervals.
* **SPSC Dispatch**: Low-overhead parsing from JSON-RPC to priority-ordered channels.
