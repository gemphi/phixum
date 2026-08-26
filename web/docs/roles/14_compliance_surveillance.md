# Role 14: Compliance & Market Surveillance Lead

## 1. Executive Mandate

The **Compliance & Market Surveillance Lead** implements real-time safeguards against abusive trading patterns (wash trading, spoofing, layering), ensuring strict adherence to regulatory standards and auditability.

---

## 2. Architectural Tier & Connected Layers

```text
              ┌──────────────────────────────────────────────┐
              │   Layer 01: Core Domain Model & Typestates   │ ◄── [Invariable Domain Rules]
              └───────────────────────┬──────────────────────┘
                                      │ (Audit Traversal)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 13: Real-Time Risk & Gateways        │
              └───────────────────────┬──────────────────────┘
                                      │ (Audit Trail Logs)
                                      ▼
              ┌──────────────────────────────────────────────┐
              │   Layer 03: Write-Ahead Log (WAL)            │
              └──────────────────────────────────────────────┘
```

---

## 3. Key Algorithmic Capabilities

- **Self-Trade Prevention (Wash Trading Guard)**: Rejects orders that would cross with an existing active quote on the same trading desk.
- **Order-to-Trade Ratio (OTR) Monitoring**: Monitors message rates to prevent exchange penalty fines and compliance breaches.
- **Cryptographic Audit Trail**: Generates tamper-proof trade execution logs hashed to the persistent WAL buffer.

---

## 4. Codebase Reference & Architecture Mapping

| Component | Code Symbol | Crate Path | Function |
| :--- | :--- | :--- | :--- |
| **Order Validator** | `OrderRequest::validate` | `phixum-model` | Typestate verification preventing malformed or invalid orders |
| **Risk Guard** | `RiskGateway` | `phixum-risk` | Real-time policy interceptor enforcing pre-trade compliance |
| **Event Persistence** | `WalBuffer` | `phixum-persistence` | Immutable audit log storage with microsecond timestamps |
