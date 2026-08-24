#!/usr/bin/env python3
"""
Hyperliquid Perpetual Market Maker & TWAP/Iceberg Slicing (Inspired by Nautilus Trader).
Manages multi-tier liquidity quoting, inventory risk skewing, and execution slicing.
"""

from dataclasses import dataclass
from typing import List


@dataclass
class ChildSlice:
    slice_id: int
    side: str
    price: float
    quantity: float


class HyperliquidMarketMaker:
    """High-frequency perpetual market maker with inventory skewing."""

    def __init__(self, symbol: str, target_spread_bps: float = 5.0, inventory_risk_gamma: float = 0.1):
        self.symbol = symbol
        self.target_spread_bps = target_spread_bps
        self.inventory_risk_gamma = inventory_risk_gamma
        self.inventory_pos = 0.0

    def calculate_quotes(self, mid_price: float) -> tuple:
        # Avellaneda-Stoikov inventory skew: reservation_price = mid - (q * gamma * sigma^2)

        skew_offset = self.inventory_pos * self.inventory_risk_gamma * 5.0
        reservation_price = mid_price - skew_offset

        half_spread = mid_price * (self.target_spread_bps / 10_000.0) / 2.0
        bid = reservation_price - half_spread
        ask = reservation_price + half_spread
        return round(bid, 2), round(ask, 2)

    def slice_twap_order(self, side: str, total_qty: float, slices: int, limit_price: float) -> List[ChildSlice]:
        slice_qty = total_qty / slices
        return [
            ChildSlice(slice_id=i + 1, side=side, price=limit_price, quantity=round(slice_qty, 4))
            for i in range(slices)
        ]


def main():
    print("=" * 75)
    print("   PHINIX HYPERLIQUID PERPETUAL MARKET MAKER & SLICING (NAUTILUS COMPATIBLE)")
    print("=" * 75)

    mm = HyperliquidMarketMaker("BTC-PERP", target_spread_bps=4.0, inventory_risk_gamma=0.2)
    mid = 65000.0

    # Case 1: Flat inventory
    mm.inventory_pos = 0.0
    bid1, ask1 = mm.calculate_quotes(mid)

    # Case 2: Long inventory -> Skew down to incentivize selling
    mm.inventory_pos = 5.0
    bid2, ask2 = mm.calculate_quotes(mid)

    print(f"\n[+] Instrument               : {mm.symbol}")
    print(f"[+] Mid Price                : ${mid:,.2f}")
    print(f"[+] Flat Inventory (0 BTC)   : Bid ${bid1:,.2f} | Ask ${ask1:,.2f}")
    print(f"[+] Long Inventory (+5 BTC)  : Bid ${bid2:,.2f} | Ask ${ask2:,.2f} (Skewed Down)")

    print("\n--- TWAP Execution Slicing (10 BTC parent order) ---")
    slices = mm.slice_twap_order(side="BUY", total_qty=10.0, slices=5, limit_price=64985.0)
    for s in slices:
        print(f"  Child Slice #{s.slice_id}: {s.side:<4} {s.quantity} BTC @ ${s.price:,.2f}")

    print("\n[OK] Hyperliquid market maker simulation executed successfully.")


if __name__ == "__main__":
    main()
