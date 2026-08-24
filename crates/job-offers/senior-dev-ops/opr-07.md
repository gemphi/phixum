# OPR-07 · Market Data Stream Optimization

## Motivation
In peak market conditions (such as volatile expirys or price breaks), market data feed volumes can spike to tens of thousands of messages per second. If the processing thread cannot keep pace with the ingestion thread, message buffers will overflow, leading to queue latency and stale pricing. Operating low-latency trading engines requires minimizing allocation overhead and queuing delays during market tick processing.

## Industry Best Practices
1. **Lock-Free Bounded Channels**: Single-producer single-consumer (SPSC) queues allow memory to be passed between threads with zero lock contention and minimal overhead.
2. **Preallocated Ring Buffers**: Utilizing bounded arrays to avoid dynamic allocations during market updates.
3. **Task Isolation**: Isolating network packet processing from pricing calculations so that CPU-bound operations do not block socket reads.

## Decisions & Justification in PHIXUM
* **SPSC Queue Configuration**: PHIXUM implements SPSC crossbeam channels to bridge the network thread ([phixum-deribit](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-deribit)) and the processing loop ([phixum-strategy](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-strategy)). The channel capacity is set to **4096**.
* **Zero Allocation Queue Elements**: Queue entries utilize structured `MarketDataTick` and `DvolvUpdate` enums. Because the elements are fixed-size and pass ownership directly, no dynamic heap allocations occur during transfer.
* **Lock-Free State Access**: The Quote Engine loads option chain states and portfolio Greeks using `ArcSwap::load()`. This lock-free snapshot pattern ensures that reader threads do not block, even when the Option Chain Manager is writing updates.

## Operational Gains
* **Buffer Overflow Protection**: The bounded capacity of 4096 prevents memory usage from scaling uncontrollably during feed spikes.
* **Low Jitter Latency**: The combination of SPSC channels and lock-free reads yields sub-microsecond queue latencies under standard trading conditions.
