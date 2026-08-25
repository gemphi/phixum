# Risk Gateway Validation Steps (`STEP.md`)

This document outlines the strict, cascading verification steps executed by the `RiskGateway` for every submitted order.

---

## 1. Cascading Validation Steps

To ensure absolute safety, the gateway processes orders through a prioritized sequence of checks:

```
[Order Ingest] ➔ [1. Basic Check] ➔ [2. Notional limits] ➔ [3. Queue Limits] ➔ [4. Greeks Limits] ➔ [5. Margin Check] ➔ [Approved]
```

1. **Basic Validity**: Ensure order quantities and prices are positive, and limit orders have a price.
2. **Notional Limits**: Validate that the order notional value ($Price \times Qty$) is below the single-order and portfolio-wide caps.
3. **Queue Limits**: Verify that active open orders on the specific contract do not exceed the instrument limit.
4. **Portfolio Greeks Exposure**: Calculate estimated post-trade Greeks impact. Check if the updated total Delta, Gamma, or Vega breaches aggregate limits.
5. **Margin Requirements**: Enforce linear ownership of `CollateralResource` to ensure locked margin exceeds the required amount.

---

## 2. Recovery & Rejection

* If **any step fails**, the gateway immediately halts execution, returns an explicit `RiskRejection` error, and frees any tentative collateral locks.
* If **all steps succeed**, the order is approved, open order counts increment, and the collateral resource is moved directly to the execution pipeline.
