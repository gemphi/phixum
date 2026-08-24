---
id: code-style
title: Code Style
---

All Rust code must adhere to the following standards:

* **Limits**: No file should exceed ~200 lines of code where possible.
* **Infallibility**: Locks must use infallible mutexes and panic immediately on poison.
* **Generic Math**: Analytical models should stay pure, generic over floats, and allocations-free.
