---
id: testing
title: Testing Suite
---

Our multi-layered testing guarantees correctness:

* **Unit Tests**: Test math libraries and individual components in isolation.
* **Property Tests**: Leverage `proptest` to verify algebraic invariants of option Greeks over bounded domains.
* **Integration Tests**: Replay historical tick datasets against sandbox clients to audit execution and strategy returns.
