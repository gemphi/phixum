# Interview Preparation Guide - Full Stack Developer (Payments Team)

This guide is designed to prepare you for the Full Stack Developer role in the Payments Team at **Zepz** (WorldRemit / Sendwave), focused on building the internal operational portals ("Mission Control") and bridging backend logic with real-world interfaces.

---

## 1. Role Context: Zepz Payments & "Mission Control"

Zepz handles global cross-border remittances. In the Payments Team, your users are internal operations, customer support, and compliance officers who monitor millions of transactions.
* **Why Retool?** Retool allows rapid development of internal tools. A pragmatic developer knows when to write a custom React application (for customer-facing or pixel-perfect pages) and when to use Retool (for internal tools where delivery speed is critical).
* **End-to-End Ownership:** You must show you can trace a payment issue from a PostgreSQL database lock, up through a Java/Python API service, and onto a dashboard widget.

---

## 2. Core Technical Review

### Backend (Java & Python APIs)
* **API Idempotency:** Critical in payments. An API must handle retries safely. If a request is resent due to a network timeout, the backend must use an *idempotency key* to ensure it processes the transaction exactly once.
* **Concurrency:** Managing race conditions in balance updates or transaction state transitions. Understand lock patterns in database transactions (Pessimistic vs. Optimistic locking).

### Databases (PostgreSQL)
* **ACID Transactions:** Under high volume, transactions must maintain data consistency.
* **Schema Design:** Designing structured tables for ledgers. For example, a ledger table should never allow updating existing rows; instead, it should be append-only (double-entry bookkeeping) to maintain audit trails.
* **Postgres Performance:** Indexing foreign keys, managing JSONB column performance, and connection pool sizing.

### Frontend & Retool Integration
* **Retool Architecture:** Integrating Retool with Postgres, REST, or gRPC APIs. Running queries, scripting client-side business logic in JavaScript, and managing access permissions.
* **JavaScript / TypeScript / React:** Creating custom components in Retool when standard widgets are insufficient.

---

## 3. Targeted Technical Scenarios & Q&As

### Q1: How do you prevent double-charging or double-crediting in a payment system under network failure?
* **Sample Response:** *"I enforce API Idempotency. The frontend or upstream client must send a unique `Idempotency-Key` (typically a UUID) for each transaction request. When the API receives the request, it checks the database inside a transaction block to see if that key exists. If it does, the backend returns the cached response of the previous execution immediately, bypassing the payment gateway loop. If the key is new, the server inserts the key with a 'pending' state, executes the transaction, saves the final result, and commits. This guarantees that even if a client retries the request due to a network timeout, they will never be charged twice."*

### Q2: Zepz values pragmatism ("Done is Better than Perfect"). Give an example of how you apply this in engineering.
* **Sample Response:** *"Pragmatism means matching the tool to the business cost. For example, when operations teams needed a dashboard to resolve payment anomalies and approve flagged transactions, building a custom React/Redux app would take weeks of design, routing, and boilerplate. Instead, I used Retool to design a drag-and-drop UI, writing custom SQL queries and REST hooks in Javascript to link our Postgres ledger and Java API. This took two days and immediately unlocked operations. However, for core transaction logic or math solvers, I write highly optimized, fully tested code (like our black-scholes formulas and gRPC stream interfaces in PHIXUM), because those require strict correctness and performance."*

### Q3: How do you design a database schema for a transactional ledger?
* **Sample Response:** *"A transactional ledger must be audit-compliant. I implement double-entry bookkeeping, which means the ledger table is append-only—we never run `UPDATE` on transaction amounts. Each transaction consists of a credit and a debit entry. The balance is computed by summing the entries. We use UUIDs for transactions, store timestamps in UTC with high precision, and enforce foreign key constraints pointing to user accounts and transaction types. To optimize performance, we write transaction details to an append-only log and maintain a separate, cached 'account balance' table updated via database triggers or application events."*

### Q4: How do you debug a performance issue where a dashboard takes over 10 seconds to load?
* **Sample Response:** *"I start by isolating the problem layer. In the browser developer tools, I inspect the network tab to check if the bottleneck is network transport, frontend rendering, or backend API response time. If it's the backend API, I check the database query execution plan (`EXPLAIN ANALYZE`). Slow loading is often due to missing indexes on join columns (like foreign keys), table locks, or pulling too much historical data. I resolve this by indexing key columns, introducing cursor-based pagination so we only fetch 50 items at a time, or implementing a Redis cache for dashboard metrics that do not require real-time accuracy."*

---

## 4. Key Questions to Ask the Interviewer
* *"How does the payments team handle reconciliation with external banks and payment gateways? Is this automated or done via dashboards?"*
* *"What is the split in your developer portal between Retool and custom-built frontends?"*
* *"How do you handle schema migrations on high-volume transactional databases with zero downtime?"*
