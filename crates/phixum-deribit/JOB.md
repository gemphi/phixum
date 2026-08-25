# Keyrock Rust Lead Career Path (`JOB.md`)

Maps the specific engineering targets, responsibilities, and daily routines of the **Technical Lead: Rust** within the `phixum-deribit` codebase.

---

## 1. Targeted Role Invariants

* **Technical Lead: Rust (Platform Node)**:
  * *Codebase Ownership*: `@/crates/phixum-deribit` and low-overhead network integrations.
  * *Mastery Proofs*: High-performance asynchronous socket clients, non-blocking lock scopes, and zero-allocation JSON-RPC parsing.

---

## 2. Daily Engineering Routine (Dailies)

```
08:00 (Connection Auditing) ➔ 13:00 (JSON-RPC Parser Optimisation) ➔ 16:00 (High-Throughput Load Tests)
```

* **08:00 - Socket Health Review**: Audit WebSocket connection logs, looking for unexpected TCP disconnects, TLS session handshake timeouts, or heartbeat latency spikes.
* **13:00 - Parsing & Memory Manicure**: Optimize JSON decoding performance. Ensure raw payloads deserialize directly into pre-allocated memory pools.
* **16:00 - Core Pinning Verification**: Profile Thread Core 0 utilization, ensuring no heavy CPU calculations are scheduled onto the market-data ingestion thread.

---

## 3. Core Crate Implementation Tasks

* **Non-Blocking Lock Scopes**: Maintain strict, scoped lock guards for access tokens to prevent holding mutexes across `.await` boundaries.
* **Network Resilience**: Implement exponential backoff retry policies and automatic re-subscriptions to handle network disconnects.
* **Performance Tuning**: Keep parsing and SPSC dispatch latencies under 5 microseconds, ensuring raw packets are converted to system events immediately.
