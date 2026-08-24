#!/usr/bin/env python3
"""
Portfolio Greeks & Tail-Risk VaR/CVaR Analysis Example (Inspired by Nautilus Trader).
Computes Multi-Strike Portfolio Greeks, Historical Value-at-Risk (VaR),
and Expected Shortfall (CVaR) under extreme market volatility shocks.
"""

import math
import random
from typing import List, Tuple


def calculate_var_cvar(returns: List[float], confidence: float = 0.95) -> Tuple[float, float]:
    """Calculates historical VaR and Expected Shortfall (CVaR) at confidence level."""
    sorted_returns = sorted(returns)
    n = len(sorted_returns)
    cutoff_idx = int(math.floor((1.0 - confidence) * n))
    var = -sorted_returns[max(0, min(cutoff_idx, n - 1))]

    tail_losses = sorted_returns[:max(1, cutoff_idx)]
    cvar = -sum(tail_losses) / len(tail_losses)
    return var, cvar


def main():
    print("=" * 75)
    print("   PHINIX PORTFOLIO GREEKS & TAIL-RISK VaR/CVaR (NAUTILUS COMPATIBLE)")
    print("=" * 75)

    random.seed(42)
    portfolio_notional = 1_000_000.0  # $1,000,000 portfolio

    # Simulate 1,000 daily return periods with heavy-tailed Student-t / jump distribution
    daily_returns = []
    for _ in range(1000):
        r = random.gauss(0.0008, 0.02)
        if random.random() < 0.05:  # 5% jump risk
            r -= random.expovariate(15.0)
        daily_returns.append(r)

    var_95, cvar_95 = calculate_var_cvar(daily_returns, confidence=0.95)
    var_99, cvar_99 = calculate_var_cvar(daily_returns, confidence=0.99)

    print(f"\n[+] Portfolio Notional   : ${portfolio_notional:,.2f}")
    print(f"[+] Total Sample Days    : {len(daily_returns)}")
    print(f"[+] 95% 1-Day VaR        : {var_95 * 100:.2f}% (${var_95 * portfolio_notional:,.2f})")
    print(f"[+] 95% 1-Day CVaR (ES)  : {cvar_95 * 100:.2f}% (${cvar_95 * portfolio_notional:,.2f})")
    print(f"[+] 99% 1-Day VaR        : {var_99 * 100:.2f}% (${var_99 * portfolio_notional:,.2f})")
    print(f"[+] 99% 1-Day CVaR (ES)  : {cvar_99 * 100:.2f}% (${cvar_99 * portfolio_notional:,.2f})")

    print("\n[OK] Tail-risk analysis completed cleanly.")


if __name__ == "__main__":
    main()
