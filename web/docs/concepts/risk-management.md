---
id: risk-management
title: Institutional Risk & Collateral Safety
sidebar_position: 3
---

# Institutional Risk & Collateral Safety

Risk management in options trading is multidimensional, non-linear, and time-critical. **Phixum** enforces risk boundaries through **Move-VM inspired linear resource types**, cross-margin evaluation, and real-time stress testing.

```mermaid
%%{init: {'theme': 'base', 'themeVariables': {'background': 'transparent', 'mainBkg': 'transparent', 'nodeBorder': '#38bdf8', 'clusterBkg': 'transparent', 'clusterBorder': '#475569', 'lineColor': '#818cf8', 'textColor': '#f8fafc', 'primaryTextColor': '#f8fafc', 'nodeTextColor': '#f8fafc', 'edgeLabelBackground': '#0f172a'}}}%%
graph LR
    subgraph PreTrade ["Pre-Trade Risk Gateway"]
        Order[Proposed Limit Order] --> LinearCheck[Linear Collateral Resource Check]
        LinearCheck --> GreekLimit[Portfolio Greeks Bound Check]
        GreekLimit --> FatFinger[Fat-Finger Price Deviation Filter]
    end

    subgraph PostTrade ["Real-Time Post-Trade Monitor"]
        Fill[Execution Fill] --> CrossMargin[Cross-Margin Calculator]
        CrossMargin --> VaR[Monte Carlo / Historical VaR]
        VaR --> DeltaHedge[Delta Neutral Auto-Hedger]
    end

    FatFinger -->|Pass| DMA[Dispatched to Exchange]
    DMA --> Fill
```

---

## 1. Linear Resource Typestates for Collateral

Inspired by the **Move** programming language developed for **Diem**, collateral in Phixum cannot be copied, implicitly dropped, or double-allocated. Rust's ownership system enforces linear resource typestates at compile-time:

```rust
pub struct Collateral<T> {
    amount: u64,
    currency: T,
    _marker: std::marker::PhantomData<T>,
}

// Collateral cannot be duplicated (no Clone implementation)
impl<T> Collateral<T> {
    pub fn allocate(self, amount: u64) -> (Collateral<T>, AllocatedMargin<T>) {
        assert!(self.amount >= amount, "Insufficient unallocated collateral");
        (
            Collateral { amount: self.amount - amount, currency: self.currency, _marker: std::marker::PhantomData },
            AllocatedMargin { amount, currency: self.currency, _marker: std::marker::PhantomData }
        )
    }
}
```

---

## 2. Multidimensional Greek Limits

The `RiskGateway` monitors portfolio sensitivities against configurable desk limits:

| Risk Parameter | Definition | Hard Limit Action |
|:---|:---|:---|
| **Portfolio Delta ($\Delta$)** | Net directional exposure to underlying spot | Triggers immediate TWAP hedge execution |
| **Portfolio Gamma ($\Gamma$)** | Rate of change of portfolio Delta | Restricts new long/short gamma quotes |
| **Portfolio Vega ($\mathcal{V}$)** | Sensitivity to 1% shift in implied volatility | Adjusts volatility skew quote widths |
| **Portfolio Theta ($\Theta$)** | Daily time-decay yield/cost | Balances carrying cost vs tail risk |
| **Value at Risk (99% 1-day VaR)** | Maximum expected loss under parametric distribution | Quarantines risk desk and pages CRO |
