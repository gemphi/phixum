# Algorithmic Slicing & Execution

`phixum-trading` and `phixum-execution` provide execution slicing algorithms to minimize market impact when routing large orders.

---

## 1. Algorithmic Slicing Models

```
           [ Parent Order: Total Quantity = Q ]
                            │
            +---------------+---------------+
            |               |               |
            ▼               ▼               ▼
      +-----------+   +-----------+   +-----------+
      |   TWAP    |   |   VWAP    |   |  Iceberg  |
      | Time Slices|  | Vol Slices|   | Display   |
      | S = Q / N |   | S = Q * w |   | S = Limit |
      +-----------+   +-----------+   +-----------+
            │               │               │
            +---------------+---------------+
                            │
                            ▼
           +---------------------------------+
           |      Emit Child Order Slice     |
           |      (Price, Size, Venue ID)    |
           +---------------------------------+
```

- **TWAP (`TwapExecutor`)**: Divides quantity evenly across discrete time windows.
- **VWAP (`VwapExecutor`)**: Slices orders according to intraday volume profiles.
- **Iceberg (`IcebergExecutor`)**: Dispatches small visible limit orders while hiding total reserves.
