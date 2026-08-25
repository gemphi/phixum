# `phixum-core` — Foundational Primitives, Fixed-Precision Arithmetic & Lifecycles

`phixum-core` provides zero-allocation mathematical primitives, high-resolution nanosecond timestamps, currency types, and actor component lifecycle state machines for the PHIXUM options platform.

---

## 1. Architectural Mission & Invariant Guarantees

In high-frequency quantitative systems, subtle precision loss in floating-point calculations or non-monotonic timestamps causes ordering errors, race conditions, and incorrect PnL attribution. `phixum-core` establishes unambiguous, strongly-typed representations across the entire single-binary execution tree.

```
       +-------------------------------------------------------+
       |                  phixum-core Primitives               |
       +-------------------------------------------------------+
                                  │
         +------------------------+------------------------+
         |                        |                        |
         ▼                        ▼                        ▼
  +--------------+         +--------------+         +--------------+
  |    Time      |         |  Quantities  |         |  Currencies  |
  | UnixNanos    |         | Price & Qty  |         | Money & ISO  |
  | 64-bit Nanos |         | Scaled Reps  |         | Multi-Asset  |
  +--------------+         +--------------+         +--------------+
         │                        │                        │
         +------------------------+------------------------+
                                  │
                                  ▼
       +-------------------------------------------------------+
       |           Component Lifecycle State Machine           |
       |  Uninitialized -> Starting -> Running -> Stopping     |
       +-------------------------------------------------------+
```

---

## 2. Component Design & API Reference

### A. High-Resolution Nanosecond Time (`UnixNanoseconds`)
- Stores continuous time as raw 64-bit unsigned nanoseconds (`u64`) from the UNIX Epoch.
- Zero-copy timestamp differences (`Sub<UnixNanoseconds>`) returning elapsed duration in nanoseconds without floating-point conversion.
- Direct helper conversions for milliseconds (`as_millis()`) and seconds (`as_secs()`).

```rust
use phixum_core::UnixNanoseconds;

let t0 = UnixNanoseconds::now();
// ... execute quoting cycle ...
let t1 = UnixNanoseconds::now();
let elapsed_nanos = t1 - t0;
println!("Cycle took {} ns", elapsed_nanos);
```

### B. Scaled Numeric Quantities (`Price` & `Quantity`)
- Embeds display precision (`u8`) directly within the value struct.
- Enforces explicit multiplication rules (`price.multiply_qty(quantity)`) to prevent cross-venue sizing errors (e.g. Satoshi vs Bitcoin, Wei vs Ether).

### C. Multi-Asset Cash Ledger (`Currency` & `Money`)
- ISO symbol standardizer (`Currency::usd()`, `Currency::btc()`, `Currency::eth()`).
- Signed money balances with non-negative assertions on collateral reserves.

### D. Component State Machine (`Component`, `Lifecycle`, `ComponentState`)
- Standardized state lifecycle for all active worker engines:
  $$\text{Uninitialized} \xrightarrow{\text{start()}} \text{Starting} \rightarrow \text{Running} \xrightarrow{\text{stop()}} \text{Stopping} \rightarrow \text{Stopped}$$
- Automatic transition to `Faulted` on panic or unrecoverable hardware disconnects.

---

## 3. Asymptotic Complexity & Memory Layouts

| Type | Memory Footprint | Alignment | Operations Complexity |
| :--- | :---: | :---: | :---: |
| `UnixNanoseconds` | `8 bytes` (`u64`) | 8-byte aligned | $O(1)$ add, sub, compare |
| `Price` | `16 bytes` (`f64` + `u8` + padding) | 8-byte aligned | $O(1)$ math, zero-allocation |
| `Quantity` | `16 bytes` (`f64` + `u8` + padding) | 8-byte aligned | $O(1)$ math, zero-allocation |
| `Money` | `8 bytes` (`f64`) | 8-byte aligned | $O(1)$ balance addition |
| `ComponentState` | `1 byte` (`enum`) | 1-byte aligned | $O(1)$ state transitions |

---

## 4. Module Organization

```
phixum-core
├── Cargo.toml
├── README.md
├── FLOW.md
└── src
    ├── lib.rs          # Re-exports and core test suite
    ├── time.rs         # Nanosecond timestamp arithmetic
    ├── currency.rs     # Currency and cash balance structs
    ├── quantity.rs     # Scaled price and quantity primitives
    └── component.rs    # Actor component lifecycle state machines
```
