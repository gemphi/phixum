# Orders, Advanced Contingency Instructions & Lifecycle State Progression

PHIXUM provides standard and advanced algorithmic order types, contingency instructions (OCO, OTO, OUO), and monotonic order state progression across centralized and decentralized venues.

---

## 1. Supported Order Types & Execution Instructions

| Order Type | Description | Time In Force | Execution Behavior |
| :--- | :--- | :--- | :--- |
| **`LIMIT`** | Enters book at specified price or better | `GTC`, `IOC`, `FOK`, `GTD` | Passive Maker or Aggressive Taker |
| **`MARKET`** | Executes immediately against available depth | `IOC`, `FOK` | Guaranteed Execution / Slippage |
| **`STOP_LIMIT`** | Limit order triggered by stop price index | `GTC`, `GTD` | Passive upon trigger |
| **`STOP_MARKET`**| Market order triggered by stop price index | `IOC` | Taker upon trigger |
| **`POST_ONLY`** | Reject if order would cross spread | `GTC` | Strictly Maker / Fee Rebate |
| **`REDUCE_ONLY`**| Closes existing position exposure only | `GTC`, `IOC` | Rejects if size > position |

---

## 2. Monotonic Order State Progression

```
              +---------------------+
              |         New         |
              +---------------------+
                         │
                         │  Submit to Venue
                         ▼
              +---------------------+
              |      Submitted      |
              +---------------------+
                         │
         +---------------+---------------+
         │                               │
         │ (Partial Fill)                │ (Full Fill)
         ▼                               ▼
  +--------------+               +---------------+
  |PartiallyFill |               |    Filled     |
  +--------------+               +---------------+
         │                               │
         │ (Remaining Fill)              │ (Terminal)
         +------------------------------>+
```

---

## 3. Order Contingencies & Triggers

- **One-Cancels-Other (`OCO`)**: Linking a take-profit limit order and a stop-loss order. When one fills, the second is automatically cancelled.
- **One-Triggers-Other (`OTO`)**: Submitting a parent limit order that automatically places a child stop-loss order upon fill confirmation.
- **One-Updates-Other (`OUO`)**: Adjusting child limit prices dynamically based on parent execution fills.
