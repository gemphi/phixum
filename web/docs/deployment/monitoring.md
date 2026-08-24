---
id: monitoring
title: Prometheus Monitoring
---

Exposes an HTTP `/metrics` endpoint to feed dashboards:

* **Greeks Exposure**: Delta/Vega gauges.
* **Execution Latency**: Detailed histograms measuring pricing and routing times.
* **Fill Volumes**: Counter of committed options fills.
