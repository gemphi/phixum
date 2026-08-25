# `phixum-analysis` Performance & Risk Data Flow (`FLOW.md`)

Pictorial architecture and data flow for quantitative performance attribution and tail-risk calculations.

---

## 1. Return Analytics Flow

```mermaid
graph LR
    Returns[Return Series r_1..r_N] --> Mean[Mean Return]
    Returns --> Var[Variance & StdDev]
    Returns --> Down[Downside Variance]
    Mean --> Sharpe[Sharpe Ratio]
    Var --> Sharpe
    Mean --> Sortino[Sortino Ratio]
    Down --> Sortino
```

---

## 2. Peak-to-Trough Drawdown & VaR Flow

```mermaid
graph TD
    Curve[Equity Curve E_0..E_T] --> Peak[High Water Mark Peak Tracker]
    Peak --> DD[Drawdown = (Peak - Current) / Peak]
    DD --> MDD[Record Maximum Drawdown]
    
    Returns[Sorted Returns Low to High] --> Index[Index = (1 - Conf) * N]
    Index --> VaR[Value at Risk - Quantile Cutoff]
    Index --> Tail[Average of Tail Losses]
    Tail --> CVaR[Expected Shortfall / CVaR]
```
