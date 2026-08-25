# WebSocket Handshake & Execution Steps (`STEP.md`)

This document outlines the sequential steps executed by `phixum-deribit` to establish connectivity and process exchange executions.

---

## 1. Handshake & Feed Connection Steps

```
[TCP Connect] ➔ [1. TLS Handshake] ➔ [2. REST Authenticate] ➔ [3. WebSocket Auth] ➔ [4. Subscribe Channels]
```

1. **TCP Connection**: Open asynchronous TCP stream connections to Deribit endpoints (testnet or production) using `tokio::net::TcpStream`.
2. **TLS Handshake**: Wrap the TCP socket inside `tokio-native-tls` to secure websocket communications.
3. **REST Authentication**: Submit credentials via HTTP REST post requests, securing token parameters. This uses safe lock scopes that prevent holding mutexes across `.await` boundaries:
   ```rust
   let needs_auth = self.access_token.lock().unwrap().is_none();
   if needs_auth { self.authenticate().await }
   ```
4. **WebSocket Authentication**: Submit WebSocket authorization frames containing the secure token.
5. **Channel Subscription**: Broadcast JSON-RPC channel subscription commands.
6. **Heartbeat Loop**: Spawn concurrent heartbeat intervals (every 30 seconds) to audit channel integrity and trigger reconnect loops on timed-out responses.

---

## 2. Order Submission Steps

When executing active quotes via the `DeribitAdapter`:

1. **Staging Lock**: Capture local `CollateralResource` locks to prevent margin leaks.
2. **JSON-RPC Format**: Encode a `private/buy` or `private/sell` limit order envelope with client IDs.
3. **Socket Submission**: Dispatch the frame over the secure `WebSocketStream`.
4. **Ack Capture**: Parse the return execution ack, updating local order states.
