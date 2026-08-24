# Mock Interview Guide - Senior Full Stack Engineer (Payments Team)

This document contains exactly **32 role-specific questions and detailed answers** designed to prepare you for interviews at **Zepz** (WorldRemit / Sendwave), specializing in full-stack Java/Python backend development, PostgreSQL, React, and Retool operational dashboard design.

---

## Technical Backend & API Design (Questions 1 - 10)

### Q1: How do you design an API endpoint to support payment creation safely under network timeouts?
**Answer:** I enforce **API Idempotency**. The API accepts a unique `Idempotency-Key` (typically a UUID) in the headers. When a request is received, the backend checks a Redis or Postgres table for that key. If the key exists with a 'success' status, we return the cached response. If it exists with a 'pending' status, we return a 409 Conflict. If the key is new, we insert it as 'pending', execute the payment loop, update the status to 'success' (or 'failed'), store the response, and return it. This guarantees that client retries due to network timeouts never duplicate a payment.

### Q2: What is the difference between gRPC and REST APIs, and when would you use each?
**Answer:** **gRPC** uses HTTP/2 for transport and Protocol Buffers for serialization, making it binary, compact, and extremely fast. It supports bidirectional streaming and enforces strong contracts. **REST** uses HTTP/1.1 and typically JSON, which is text-based, human-readable, and widely supported. I use gRPC for high-throughput, low-latency microservice-to-microservice communications (like internal order streams). I use REST for public APIs or browser integrations where client compatibility and standard JSON rendering are preferred.

### Q3: Explain how you handle Dependency Injection in a Java Spring Boot application.
**Answer:** In Spring Boot, **Dependency Injection** is managed by the Spring IoC container. I use the `@Autowired` annotation, but the best practice is **Constructor Injection** (which enables immutability and makes unit testing easier without needing to boot Spring). Classes decorated with `@Component`, `@Service`, or `@Repository` are registered as beans. Spring automatically instantiates them, resolves their dependencies, and injects them at startup.

### Q4: How do you implement concurrency control in a database application to prevent race conditions during account balance updates?
**Answer:** I use two main strategies:
1. **Optimistic Locking:** Useful when conflicts are rare. We add a `version` column to the table. When updating, we check `WHERE id = ? AND version = ?` and increment the version. If another transaction modified it, the write fails, and we retry.
2. **Pessimistic Locking:** Useful in high-conflict payment ledgers. We execute `SELECT balance FROM accounts WHERE id = ? FOR UPDATE`. This locks the row at the database level, forcing other transactions trying to read or update that row to block until our transaction commits.

### Q5: How do you run asynchronous tasks in Python, and how does Python's GIL impact this?
**Answer:** For I/O-bound operations (like waiting on database queries or payment gateway API calls), I use Python's **`asyncio`** framework, which runs on a single-threaded event loop. Python's **GIL (Global Interpreter Lock)** limits execution to one thread at a time, meaning multi-threading does not provide true parallel CPU execution. For CPU-bound tasks (like parsing large datasets), I use the `multiprocessing` library to spawn separate OS processes, bypassing the GIL.

### Q6: What is Hibernate/JPA, and what is the danger of the "LazyInitializationException"?
**Answer:** **JPA (Java Persistence API)** is a specification for Object-Relational Mapping, and **Hibernate** is its implementation. A `LazyInitializationException` occurs when we attempt to access a lazily-loaded relationship (e.g., `user.getOrders()`) after the JPA EntityManager/Session has closed (typically outside the `@Transactional` boundary). I prevent this by: (1) using eager fetching selectively, (2) using `JOIN FETCH` in JPQL queries, or (3) keeping the session open during view rendering.

### Q7: Describe domain-driven design (DDD) and how it applies to full-stack applications.
**Answer:** DDD is an software design approach focusing on mapping the business domain into code. We define **Bounded Contexts** (e.g., separating "Payments" from "User Accounts"). Within a context, we use **Aggregates** (groups of objects treated as a single unit, like an Order and its OrderItems), **Value Objects** (immutable objects defined by their attributes, like a Money object with amount and currency), and **Entities** (objects with unique identities). This structures microservices to align with business teams.

### Q8: How do you configure logging and distributed tracing across microservices in production?
**Answer:** I configure structured logging (emitting JSON logs containing timestamp, level, microservice name, trace ID, and span ID). I integrate **OpenTelemetry** with our Java and Python services. When a request enters the API Gateway, a unique `trace_id` is generated and injected into the HTTP headers (W3C trace context). As the request traverses other microservices (via REST or gRPC), the trace ID is propagated. The logs are forwarded to ELK or Datadog, allowing us to trace a single request's execution path.

### Q9: What is the difference between a SQL and a NoSQL database, and how do you choose?
**Answer:** **SQL databases** (like PostgreSQL) are relational, enforce schema constraints, and guarantee ACID compliance, making them essential for financial transactions and billing systems. **NoSQL databases** (like MongoDB) are document-based, schema-less, and scale horizontally more easily. I choose SQL for core transaction ledgers where integrity is critical, and NoSQL for read-heavy, unstructured data like audit trails, user preferences, or session caches.

### Q10: How do you manage data migration in a Java Spring Boot application?
**Answer:** I use tools like **Flyway** or **Liquibase**. When the application starts, it checks the `schema_version` metadata table in the database. If there are new migration SQL scripts (e.g., `V2__add_status_column.sql`) in the resources folder, Flyway executes them in numerical order before the Spring application context finishes booting. This keeps database schemas synchronized with application code changes.

---

## Frontend, Retool & UI Integration (Questions 11 - 18)

### Q11: Zepz values pragmatism ("Done is Better than Perfect"). Why is Retool a good choice for internal tools compared to custom React code?
**Answer:** Retool is a low-code platform that provides pre-built UI components (tables, forms, buttons) and handles database/API integrations out of the box. Building a custom React app for internal operators requires setting up routing, styling, state management, and authentication, which takes weeks. With Retool, I can build a fully functional "Mission Control" panel to search database logs and trigger API calls in days. This frees up developer time to focus on core payment APIs and performance challenges.

### Q12: How do you connect a Retool application to a PostgreSQL database and secure it?
**Answer:** I add PostgreSQL as a Resource in the Retool administrator panel. To secure it, I write read-only DB credentials for standard queries. If the tool needs write permissions, I create separate, restricted database users that have access to execute only specific stored procedures or tables. I enable SSL connection configurations, restrict database traffic to only allow Retool's IP addresses, and enforce SSO (Single Sign-On) authentication for internal users.

### Q13: How do you build custom components in Retool when the built-in widgets are not enough?
**Answer:** Retool allows us to write **Custom Components** using React. We write a custom React component using HTML/JS and wrap it inside a Retool container. The container exposes a model that can pass data to and from the parent Retool application. The custom component listens for changes using `Retool.subscribe(model => ...)` and triggers updates back using `Retool.updateModel({ key: value })`. This allows us to integrate complex visual components like interactive maps or charts.

### Q14: Explain state management in React, and how it differs from Vue.js.
**Answer:** In **React**, state is immutable and updated explicitly using hooks (like `useState` or `useReducer`) or global stores (Redux, Context API). React triggers a re-render of the component tree when state changes. In **Vue.js**, state is reactive by default (using ES6 Proxies in Vue 3). When you modify a reactive property directly (e.g., `this.count++`), Vue automatically tracks the dependency and updates the specific DOM node, avoiding broad component re-renders.

### Q15: How do you handle authentication and token storage securely on the frontend?
**Answer:** I authenticate users via OAuth 2.0 / OpenID Connect, receiving an access token and a refresh token. To prevent Cross-Site Scripting (XSS) attacks, I avoid storing tokens in `localStorage`. Instead, I store the tokens in **HttpOnly, Secure, SameSite=Strict cookies**. This prevents JavaScript code from reading the tokens. If we must store them in memory, the client stores the token in a React state variable and uses silent token refreshes via an iframe or background request.

### Q16: How do you optimize web application loading performance and bundle size?
**Answer:** I implement several frontend optimizations:
1. **Code Splitting / Lazy Loading:** Using React's `lazy` and `Suspense` to load route components only when visited.
2. **Tree Shaking:** Configuring webpack/vite to eliminate dead code.
3. **Asset Compression:** Serving compressed assets (using Brotli or Gzip) and using modern image formats like WebP.
4. **Caching:** Configuring proper HTTP cache-control headers and leveraging CDN edge caching.

### Q17: What is TypeScript, and how does it improve code quality in a large full-stack team?
**Answer:** TypeScript is a typed superset of JavaScript that compiles to plain JavaScript. It adds static type checking, interfaces, and enums. In a large team, TypeScript prevents runtime errors (like `TypeError: Cannot read property of undefined`), enforces API contracts by mapping backend models directly to frontend types, and provides code autocompletion and safe refactoring in IDEs.

### Q18: Describe your approach to CSS architecture and styling in web applications.
**Answer:** I prefer **CSS Modules** or **CSS-in-JS (Styled Components)**. CSS Modules isolate styles locally to the specific component, preventing class name collisions and global namespace pollution. I define design tokens (colors, spacing, typography) as CSS Custom Properties (CSS variables) in a global variables file. This makes managing dark modes and layout consistency straightforward.

---

## Databases & Ledger Design (Questions 19 - 26)

### Q19: Explain double-entry bookkeeping ledger design and why it is critical for payment systems.
**Answer:** Double-entry bookkeeping requires that every financial transaction has at least one debit and one credit entry, and the sum of all debits must equal the sum of all credits. In database design, this means the ledger table is **append-only**. We never run `UPDATE` on existing balances. If a user spends $10, we insert two rows: one debiting the user account and one crediting the merchant account. This maintains a complete audit trail, preventing data tampering.

### Q20: What are the differences between optimistic locking and pessimistic locking in PostgreSQL?
**Answer:**
* **Optimistic Locking:** Checks a version column during update. If another process modified the row, the query fails. It does not lock the database, making it fast and scalable when conflicts are rare.
* **Pessimistic Locking:** Uses `SELECT ... FOR UPDATE` to block other processes from reading or writing to the row. It guarantees data consistency under high conflicts but can lead to deadlocks and latency if held open too long.

### Q21: What is the PostgreSQL execution planner, and how do you use the EXPLAIN command?
**Answer:** The execution planner determines the most efficient path to retrieve data (e.g., choosing a sequential scan, index scan, or nested loop). I run `EXPLAIN ANALYZE <query>` to view the planner's decisions along with the actual execution times. I inspect the output to find if it is performing sequential scans (`Seq Scan`) on large tables, which indicates that we need to add an index.

### Q22: What is the purpose of database indexes, and how do B-tree indexes work?
**Answer:** Indexes speed up data retrieval at the cost of slower writes. A **B-tree (Balanced Tree) index** organizes data in a balanced tree structure. When querying, the engine traverses the tree nodes from root to leaf, executing log-time lookups rather than scanning the entire table. This is the default index type in PostgreSQL and MySQL, ideal for equality and range queries.

### Q23: How do you handle database connection pooling, and why is it important in a backend microservice?
**Answer:** Spawning a database connection is an expensive OS-level task (requiring socket handshakes). A connection pool keeps a set of active connections open. When a request comes in, it borrows a connection from the pool, executes the query, and returns it. If we run out of connections, requests queue up. I configure connection pools (like HikariCP for Java) to balance pool sizing against database resource limits.

### Q24: What is the WAL (Write-Ahead Logging) in PostgreSQL, and how does it ensure data durability?
**Answer:** PostgreSQL writes all modifications to a sequential write-ahead log (WAL) file on disk before applying changes to the actual database pages. If the server crashes, Postgres uses the WAL to replay transactions and restore the database to a consistent state. This ensures durability (the "D" in ACID) while minimizing random disk writes.

### Q25: Explain database sharding and partitioning, and how they differ.
**Answer:**
* **Partitioning:** Splitting a large table into smaller physical tables within the same database instance (e.g., partitioning a `transactions` table by year). The application queries a single parent table, and Postgres routes it automatically.
* **Sharding:** Distributing data across entirely separate database servers (e.g., routing users A-M to Database A and users N-Z to Database B), which requires application routing logic.

### Q26: What is a transaction deadlock, and how do you prevent it in PostgreSQL?
**Answer:** A deadlock occurs when Transaction 1 holds a lock on Row A and waits for Row B, while Transaction 2 holds a lock on Row B and waits for Row A. Neither can proceed. I prevent deadlocks by: (1) ensuring all application transactions acquire locks in the exact same order, (2) keeping transaction blocks short, and (3) setting a low lock timeout so blocked transactions fail and release their locks.

---

## Behavioral & Scenario-Based (Questions 27 - 32)

### Q27: How do you handle a production incident where a payment gateway starts returning errors?
**Answer:** I follow a standard response protocol:
1. **Mitigate:** I check if the gateway failures are total. If they are, I update our configuration or use a fallback payment routing gateway to restore service immediately.
2. **Communicate:** I notify customer support and product managers about the gateway status and estimated resolution.
3. **Investigate:** I query our Elasticsearch logs to pinpoint the exact failure codes. If it's a gateway timeout, I work with their support team.
4. **Follow-Up:** Once resolved, I implement circuit breakers (like Resilience4j in Java) to automatically drop back to alternative payment routes if failures exceed a set threshold.

### Q28: Zepz values velocity. How do you balance the need for fast delivery with maintaining high code quality?
**Answer:** I apply pragmatism. For internal operational tools where the risk is low, I use rapid application platforms like Retool to deliver tools quickly. However, for core financial APIs where a bug can cost money, I prioritize correctness. I write comprehensive unit and integration tests (using Mockito and Testcontainers) and require peer reviews. I automate formatting and linting in our CI pipelines, ensuring velocity does not compromise safety.

### Q29: How do you handle code reviews and ensure engineering standards in a fast-moving, cross-functional team?
**Answer:** I treat code reviews as opportunities for knowledge sharing and maintaining high engineering standards. I use tools like SonarQube in our CI pipelines to automatically flag code coverage drops or security hotspots, allowing the human review to focus on architectural decisions, naming clarity, and design patterns. When reviewing, I focus on the "why" behind changes and pair with developers to solve complex comments, ensuring reviews are collaborative rather than blocking.

### Q30: Describe a situation where you had to work with non-technical stakeholders (like customer operations or compliance) to scope out a system dashboard.
**Answer:** At Loyal Solutions, our customer service team needed a way to manually reverse reward points that failed due to partner API timeouts. They initially asked for raw database access. Instead of direct access, I sat down with their team lead to understand their workflow. I designed a simple, secure dashboard using Retool. The dashboard allowed them to search by transaction ID and click a single "Reverse Reward" button, which internally called a secure, audited backend API. This solved their operational blocker within two days while maintaining database security and full audit logging.

### Q31: How do you approach designing a dashboard layout for users with varying levels of technical expertise?
**Answer:** I design layouts with a clean hierarchy. At the top, I display high-level status indicators (e.g., cards showing total transactions, success rates, and outstanding alerts). Deep technical details, system logs, or JSON payloads are hidden behind toggle tables or detail modals. I use clear, non-jargon labels and tooltips, ensuring operations officers can resolve payment queries without needing to read raw database schemas.

### Q32: Tell me about a time you had to optimize a system bottleneck that was causing transaction delays.
**Answer:** At Loyal Solutions, our rewards allocation API was experiencing latency during peak hours. I profiled the Spring Boot service and found that it was making serial, blocking database calls for each transaction item in a loop. I refactored the database interaction to use batch queries and introduced asynchronous thread workers to execute the allocations in parallel. This reduced API response latency from 1.2 seconds to under 80ms, resolving our transaction queue backlog.
