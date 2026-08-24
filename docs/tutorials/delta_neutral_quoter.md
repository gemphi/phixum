# Building a Delta-Neutral Options Market Maker

This tutorial demonstrates how to construct a continuous two-sided cryptocurrency options market maker that hedges its aggregate portfolio delta exposure with underlying perpetual futures.

---

## 1. Mathematical Architecture

1. **Analytical Greeks Valuation**:
   $$\Delta_{\text{call}} = \Phi(d_1), \quad \Delta_{\text{put}} = \Phi(d_1) - 1.0$$
2. **Portfolio Greeks Aggregation**:
   $$\Delta_{\text{portfolio}} = \sum_{i=1}^N Q_i \cdot \Delta_i$$
3. **Delta Hedge Rebalancing Trigger**:
   $$\text{If } |\Delta_{\text{portfolio}}| > \Delta_{\text{threshold}}, \quad \text{Route Perpetual Order: } Q_{\text{hedge}} = -\Delta_{\text{portfolio}}$$

---

## 2. Complete Runnable Example

To execute this strategy using the built-in Rust binary:

```bash
cargo run -p phixum-examples --bin example_10_options_delta_hedge
```

For Python-based research, run the equivalent script:

```bash
python examples/python/deribit_options_quoter.py
```
