# OPR-10 · Three-Phase Commit Persistence Operations

## Motivation
In options trading, transaction durability is critical. If the engine records a fill internally but fails to persist the event to the database (due to a database crash or network timeout), the system's position data becomes out of sync with the exchange. To prevent this, PHIXUM uses a staged persistence layer. While this protects against data loss, it requires a robust connection pooling and migration strategy to handle high fill rates and database maintenance.

## Industry Best Practices
1. **Staged Transaction Writes**: Utilizing a two-phase or three-phase write process (such as a staging table) to ensure records are written locally and confirmed before committing to the primary database ledger.
2. **Database Connection Pooling**: Restricting database connection counts to prevent socket exhaustion, while providing enough throughput to handle peak transaction volumes.
3. **Automated Schema Migration**: Packaging migrations as code and running them automatically on application startup to ensure schema consistency.

## Decisions & Justification in PHIXUM
* **Three-Phase Staged Persistence**: The persistence layer uses a HotStuff-inspired commit process:
  1. *Staged Write*: Inserts transaction details into the `pending_fills` staging table.
  2. *Verification*: Queries the database to confirm the record was successfully written.
  3. *Commit and Clean*: Moves the record to the primary `fills` table and deletes the entry from `pending_fills` in a single query transaction.
* **Connection Pooling Optimization**: The postgres client ([phixum-persistence](file:///c:/Users/phiac/Workspace/gemphi/phixum/crates/phixum-persistence)) uses a sqlx `PgPool` with `max_connections = 10` by default. This ensures that the engine does not exhaust database connections during peak trading activity, while providing sufficient write throughput.
* **Startup Schema Verification**: Database migrations are run automatically on startup using the `sqlx::migrate!` macro. This ensures the database schema matches the engine's requirements before the system begins quoting.

## Operational Gains
* **Zero Transaction Data Loss**: If the engine crashes after recording a fill but before committing to the primary database ledger, the transaction is replayed and resolved from the `pending_fills` table upon restart.
* **Consistent Schemas**: Packaging migrations with the application binary guarantees that database structures are kept up-to-date across staging and production environments automatically.
