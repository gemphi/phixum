---
id: persistence
title: Persistence
custom_edit_url: https://github.com/phixum/phixum/edit/latest/crates/phixum-persistence/README.md
---

The persistence component implements PostgreSQL database persistence with high-performance Write-Ahead Logging (WAL) and a HotStuff-inspired three-phase atomic commit state machine.

## Overview

phixum-persistence guarantees crash-resilience and prevents data loss during execution crashes:

* **WAL Buffer** - Memory-mapped write-ahead logging to stage in-flight fills.
* **HotStuff Commit Machine** - Three-phase atomic commit state machine (`pending -> confirmed -> committed`).
* **Fill Repository** - High-throughput SQLx client interface writing to RDS PostgreSQL.

## How is this module organized?

```
phixum-persistence/src
├── wal.rs                 # Write-Ahead Log buffer for crash-recovery
├── commit.rs              # Three-phase atomic commit state machine
├── repository.rs          # SQLx database connection and queries
└── lib.rs                 # Re-exports and repository traits
```

## Design Principles

* **Atomic Execution Safety**: To prevent "lost fills" or "double commits" if the node crashes during exchange execution, we write fills in a three-phase commit transaction:
  1. **Staging**: Write fill to `pending_fills` local write-ahead log buffer (Phase 1: Prepare).
  2. **Ack**: Confirm and coordinate with exchange adapter (Phase 2: Pre-Commit).
  3. **Persist**: Permanently commit the fill to RDS PostgreSQL database (Phase 3: Commit).
* **Crash Recovery**: On node startup, the WAL automatically replays any unresolved or stale transactions in the `pending` state before registering new trading events.
* **SQLx Integration**: Uses async SQLx over pool connections with full Postgres transactions, mapping model events directly to relational database schemas.

## Usage

Replaying WAL buffers on startup ensures absolute consistency:

```rust
let repo = FillRepository::new(postgres_pool);
let mut wal = WalBuffer::new(repo);

// Replay any pending staging records
wal.recover_and_replay().await?;
```
        
