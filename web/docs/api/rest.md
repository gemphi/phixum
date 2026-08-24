---
id: rest
title: REST Reference
---

phixum exposes a lightweight Axum-based HTTP REST service:

* **`GET /health`**: Returns system health status and active uptime.
* **`GET /metrics`**: Serves Prometheus-scraped performance statistics.
