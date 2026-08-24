# OPR-05 · Order Execution Journaling & Durability

## Motivation
In options execution, maintaining an audit trail of every submitted order, cancellation, and exchange fill is crucial. During active market-making cycles, the volume of transaction modifications is extremely high. Directly writing to a relational database on the execution thread is impossible due to connection latency and disk block bottlenecks. However, deferred or buffered writes run the risk of losing trading history if the engine crashes before flushing the records. Operational strategy demands a resilient, high-speed journaling architecture that writes execution events asynchronously while ensuring durability.

## Industry Best Practices
1. **Asynchronous Execution Buffering**: Storing execution records in high-performance memory channels (such as lock-free rings or SPSC buffers) and writing them to disk using background flush worker threads.
2. **Local Write-Ahead Logging (WAL)**: In the event of a database write failure, appending serialized events to a local, append-only WAL file to prevent data loss.
3. **Deterministic Reconciliation schemas**: Using globally unique client-side transaction identifiers (UUIDs) and mapping them to exchange-specific transaction IDs to verify position balances upon engine restarts.

## Decisions & Justification in PHIXUM
* **Asynchronous database decoupling**: The Order Manager inside [phixum-execution](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-execution) processes fills on the event loop, updating the local state maps, and dispatches the execution events via an asynchronous crossbeam channel to the persistence layer.
* **Three-Phase Database Commits**: PHIXUM implements [phixum-persistence](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-persistence) which executes a three-phase commit (inspired by HotStuff consensus) for trade records:
  1. *Staging*: Insert trade details into the `pending_fills` database table.
  2. *Verification*: Select to confirm the record was successfully written.
  3. *Commit*: Insert into the primary `fills` table and delete the entry from `pending_fills` in a single transaction.
* **WAL Fallback**: If the PostgreSQL database becomes unavailable or database queries time out, the persistence layer retries up to 3 times before serializing the record and appending it to `phixum-wal.log`. Upon database recovery or engine restart, this WAL file is replayed and truncated.

## Operational Gains
* **PostgreSQL Failure Tolerance**: The trading engine continues execution and quoting during database outages, relying on the local WAL fallback file.
* **Predictable audit trails**: Every trade event is mapped to its exact pricing context (spot price, Greeks, and IV metrics at the instant of execution), enabling execution quality audits and quantitative backtesting.
