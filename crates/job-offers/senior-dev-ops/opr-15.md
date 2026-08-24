# OPR-15 · Backtesting Sandbox Pipeline Operations

## Motivation
Quantitative research relies on backtesting trading strategies against historical market datasets. For backtesting results to be accurate, the simulation environment must replicate production execution conditions, including execution delays, order queue placement, and transaction fills. DevOps engineers maintain the data ingestion pipelines and configure sandbox environments to ensure backtests run reliably.

## Industry Best Practices
1. **Columnar Data Storage**: Using compressed, columnar file formats (such as Apache Parquet) to store and query high-frequency tick databases.
2. **Pluggable Exchange Simulators**: Designing strategy engines to interact with adapters through abstract interfaces, enabling identical execution behavior in both live and simulated modes.
3. **Discrete Event Simulation**: Simulating network latency by queueing orders in priority queues and executing them only after simulated delay periods elapse.

## Decisions & Justification in PHIXUM
* **Pluggable Sandbox Client**: PHIXUM implements a [SandboxExecutionClient](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-execution) that conforms to the common `ExchangeAdapter` trait. This design allows the Quote Engine to switch from live to simulation mode by modifying a single config parameter (`execution_mode = "sandbox"`).
* **High-Resolution Latency Modeling**: The simulation framework integrates a pluggable `LatencyModel` trait. In sandbox mode, incoming requests are queued in a `BinaryHeap<InflightCommand>` and executed after applying configurable latencies (e.g. using `StaticLatencyModel`), replicating network transmission delays.
* **CLI Research Tools**: The research crate ([phixum-research](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-research)) provides CLI command entry points (such as `backtest` and `train`) that read historical Parquet tick logs to evaluate strategy metrics like Sharpe ratio and drawdowns.

## Operational Gains
* **Realistic Backtest Validation**: Testing strategies with simulated network latencies prevents overestimating model execution performance.
* **Unified Codebase Validation**: Running the exact same code in both simulation and live environments eliminates the risk of coding discrepancies during production deployments.
