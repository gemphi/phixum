---
id: orders
title: Order Types
---

Types managing exchange order state:

* **`OrderRequest`**: Details of a new limit/market order submission.
* **`OrderAmendment`**: Modifications of order quantities or prices.
* **`OrderCancellation`**: Target ID of orders to remove.
* **`OrderStatus`**: Lifecycle state tracker (`Pending`, `Filled`, `Rejected`, `Cancelled`).
