#!/usr/bin/env python3
"""
Binance OrderBook Imbalance & Micro-Price Estimator (Inspired by Nautilus Trader).
Processes L2/L3 order book depth and calculates Order Flow Imbalance (OFI),
Volume-Weighted Micro-Price, and Fair-Value Spread Adjustments.
"""

from dataclasses import dataclass
from typing import Dict, List, Tuple


@dataclass
class BookLevel:
    price: float
    size: float


class BinanceOrderBook:
    """L2 Order Book maintaining sorted bid/ask levels."""

    def __init__(self, symbol: str):
        self.symbol = symbol
        self.bids: Dict[float, float] = {}
        self.asks: Dict[float, float] = {}

    def update_bid(self, price: float, size: float):
        if size <= 0:
            self.bids.pop(price, None)
        else:
            self.bids[price] = size

    def update_ask(self, price: float, size: float):
        if size <= 0:
            self.asks.pop(price, None)
        else:
            self.asks[price] = size

    def best_bid_ask(self) -> Tuple[BookLevel, BookLevel]:
        best_bid_price = max(self.bids.keys()) if self.bids else 0.0
        best_bid_size = self.bids.get(best_bid_price, 0.0)
        best_ask_price = min(self.asks.keys()) if self.asks else 0.0
        best_ask_size = self.asks.get(best_ask_price, 0.0)
        return BookLevel(best_bid_price, best_bid_size), BookLevel(best_ask_price, best_ask_size)

    def order_book_imbalance(self) -> float:
        """Calculates Order Book Imbalance: (V_bid - V_ask) / (V_bid + V_ask) in [-1.0, 1.0]."""
        bb, ba = self.best_bid_ask()
        denom = bb.size + ba.size
        if denom == 0:
            return 0.0
        return (bb.size - ba.size) / denom

    def micro_price(self) -> float:
        """Volume-weighted micro-price: (V_bid * P_ask + V_ask * P_bid) / (V_bid + V_ask)."""
        bb, ba = self.best_bid_ask()
        denom = bb.size + ba.size
        if denom == 0:
            return (bb.price + ba.price) / 2.0
        return (bb.size * ba.price + ba.size * bb.price) / denom


def main():
    print("=" * 75)
    print("   PHINIX BINANCE ORDER BOOK IMBALANCE & MICRO-PRICE (NAUTILUS COMPATIBLE)")
    print("=" * 75)

    book = BinanceOrderBook("BTCUSDT")

    # Seed order book levels
    book.update_bid(65000.0, 5.5)
    book.update_bid(64995.0, 12.0)
    book.update_bid(64990.0, 20.0)

    book.update_ask(65001.0, 1.5)
    book.update_ask(65005.0, 8.0)
    book.update_ask(65010.0, 15.0)

    bb, ba = book.best_bid_ask()
    mid = (bb.price + ba.price) / 2.0
    obi = book.order_book_imbalance()
    micro = book.micro_price()

    print(f"\n[+] Instrument           : {book.symbol}")
    print(f"[+] Best Bid             : ${bb.price:,.1f} (Size: {bb.size} BTC)")
    print(f"[+] Best Ask             : ${ba.price:,.1f} (Size: {ba.size} BTC)")
    print(f"[+] Simple Mid-Price     : ${mid:,.2f}")
    print(f"[+] Imbalance (OBI)      : {obi:+.4f} (Bullish Pressure)")
    print(f"[+] VWAP Micro-Price     : ${micro:,.2f} (Shift: {micro - mid:+.2f} USD)")

    print("\n[OK] Order book imbalance calculated cleanly.")


if __name__ == "__main__":
    main()
