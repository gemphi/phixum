---
id: resources
title: Resources (Linear Assets)
---

Resources are non-copyable linear types representing physical or tokenized assets. Borrowed from Diem and Move-VM design semantics, they guarantee compile-time protection against double-spending or asset leakage.

## Core Resources

* **`CollateralResource`**: Represents margin asset locks. It has **no `Clone` or `Copy` traits**, enforcing strict linear ownership.

## Safe Validation Flow

```rust
pub fn validate_order(
    &self,
    order: &OrderRequest,
    collateral: CollateralResource, // Linear ownership moves in
) -> Result<CollateralResource, RiskRejection> {
    self.validate_order_basic(order)?;
    self.validate_notional_limits(order)?;
    
    // Ownership moves out and back to the caller only on success
    let collateral = self.validate_collateral_requirements(order, collateral)?;
    
    Ok(collateral)
}
```
