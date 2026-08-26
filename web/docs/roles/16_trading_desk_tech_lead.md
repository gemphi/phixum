# Role 16: Trading Desk Tech Lead

## 1. Executive Mandate

The **Trading Desk Tech Lead** oversees end-to-end node orchestration, runtime configuration parsing, system supervision, CI/CD verification, and production reliability across all 16 architectural layers.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 16: User Application & Node CLI      │ ◄── [Node Supervisor & Orchestration]
              └───────────────────────┬──────────────────────┘
                                      │ (Lifecycle Management)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layers 01–15: Complete Phixum System       │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Infallible Configuration Validation**: Validates all network ports, risk limits, and exchange API credentials at boot time before launching the event loop.
- **Graceful Shutdown & Drain**: Cancels all outstanding limit orders and flushes the persistent WAL buffer cleanly upon SIGINT / SIGTERM.
- **Supervisor Tree Recovery**: Monitors worker task health and restarts failed components without taking down the main node.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Node Runner** | `main` | `phixum-node` | Top-level runtime coordinator launching all 16 subsystem tasks |
| **Config Parser** | `Config` | `phixum-node` | Strongly-typed configuration parser with sanity bounds checking |
| **Model Registry** | `ModelRegistry` | `phixum-ml` | Coordinates live vs shadow strategy parameters |
