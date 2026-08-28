# Quoting Execution Steps (`STEP.MD`)

The Quote Engine executes a deterministic, lock-free **Quoting Step** upon receiving any market update:

## Step-by-Step Pipeline

```
[Incoming Tick]
       │
       ▼
1. Fetch Option Chain State (ArcSwap::load)
       │
       ▼
2. Locate Active Strike Node (get_nearest_strike)
       │
       ▼
3. Compute Mid Volatility / Interpolate Surface
       │
       ▼
4. Run BS Greeks Step (Generic f32 Hot Path)
       │
       ▼
5. Inject ML Spread Parameter (SharedParams)
       │
       ▼
6. Formulate Bid/Ask Quotes around Mid-IV
       │
       ▼
7. Validate pre-trade Risk limits (RiskGateway)
       │
       ▼
8. Transfer Collateral ownership (Linear Move)
       │
       ▼
9. Submit Limit Quote to Venue
```
