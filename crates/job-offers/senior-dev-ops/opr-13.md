# OPR-13 · Operating System Optimization & Thread Pinning

## Motivation
In ultra-low-latency options trading engines, operating system thread scheduling can introduce unpredictable latency spikes (jitter). When the OS scheduler moves a time-critical trading thread from one CPU core to another, it invalidates the L1/L2 cache, resulting in performance-degrading cache misses. Furthermore, context switches caused by other system processes sharing the same core block the engine from executing transactions immediately. Isolating CPU cores and pinning hot-path threads ensures consistent execution times.

## Industry Best Practices
1. **CPU Pinning (Thread Affinity)**: Pinning low-latency worker loops (such as socket read threads and quoting engines) to dedicated CPU cores to eliminate context-switching.
2. **CPU Isolation**: Configuring the Linux kernel (using `isolcpus` in GRUB parameters) to prevent the OS scheduler from deploying general processes onto cores reserved for the trading engine.
3. **Thread Priority Tuning**: Setting process scheduling parameters to real-time (FIFO or Round Robin) priority to ensure the HFT threads preempt background system tasks.

## Decisions & Justification in PHIXUM
* **Core Affinity Pinning**: If `cpu_pinning = true` is configured in the config file, the runtime supervisor uses the `core_affinity` crate to pin the hot-path tasks:
  - The WebSocket market data receive thread (`ws_feed`) is pinned to **Core 0**.
  - The main Quote Engine processing loop (`quote_loop`) is pinned to **Core 1**.
  This guarantees that market ticks are processed instantly without being interrupted by other tasks.
* **Separation of Low-Priority Workers**: Background tasks, such as gRPC server streams, database queries, and ML training pipelines, are kept completely unpinned. They run on the shared Tokio worker pool, preventing CPU resource starvation on Cores 0 and 1.
* **Kubernetes Core Allocation**: Containers are deployed with Kubernetes CPU Manager policies configured to request static CPU cores, guaranteeing isolated, non-shared resource allocations.

## Operational Gains
* **Latency Jitter Elimination**: CPU pinning reduces P99 latency jitter, keeping quoting latency predictably under 1 millisecond in production.
* **Optimal Cache Locality**: Pinning the Quote Engine ensures pricing matrices and volatility data remain hot in L1/L2 caches, accelerating calculation speeds.
