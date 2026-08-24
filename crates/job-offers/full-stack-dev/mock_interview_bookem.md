# Mock Interview Guide — Senior Full-Stack Engineer (Bookem)

This document contains **30 role-specific questions and detailed answers** designed to prepare you for interviews at **Bookem**, a Cape Town–based SaaS company building an EMR and practice-management platform. The questions cover Python backend development, React/TypeScript frontends, PostgreSQL schema design, scheduling systems, POPIA compliance, and CI/CD with GitHub Actions. Answers reflect the candidate's actual experience (Java/Spring Boot, Django/Flask, PHP/Symfony, React, Angular) with honest framing of transferable skills and areas of active learning.

---

## Python Backend & API Design (Questions 1–8)

### Q1: You've worked with Django and Flask — how would you approach learning FastAPI for Bookem's stack?
**Answer:** The core concepts transfer directly. Django and Flask both use request/response cycles, ORM patterns, and middleware chains. FastAPI adds native async support and Pydantic-based validation, which is similar to Django REST Framework serializers but more type-safe. My approach: I'd start by building a simple endpoint with FastAPI's dependency injection (which mirrors Spring Boot's `@Autowired` pattern I've used extensively), then move to async SQLAlchemy with asyncpg — the async patterns are familiar from my Kafka event-streaming work at Loyal Solutions where we used non-blocking I/O for real-time transaction processing. The main shift is thinking in `async`/`await` throughout the request lifecycle rather than synchronous request handling.

### Q2: How do you structure a backend application for a scheduling system like Bookem?
**Answer:** I structure applications using a modular, domain-driven layout — something I've applied across Java/Spring Boot and Python projects. Each domain (appointments, patients, practitioners, billing) has its own package containing models, schemas, service layer (business logic), and API routes. The main entrypoint composes the routers. For example, the appointments module has `models/appointment.py` (ORM), `schemas/appointment.py` (validation), `services/scheduling.py` (conflict detection, slot availability), and `api/v1/appointments.py` (route handlers). This keeps the codebase navigable — when a bug report comes in about double-booking, I know exactly which files to trace. I've used this pattern at Graphigem where we separated bounded contexts for different business domains.

### Q3: How do you handle idempotency in an appointment booking API?
**Answer:** I use an idempotency key pattern — something I implemented at Ole!Connect for payment processing. The client sends a unique `Idempotency-Key` header (UUID) with the booking request. The backend checks an `idempotency_records` table inside a transaction block. If the key exists with a `success` status, we return the cached appointment response. If it exists with `pending`, we return a 409 Conflict. If the key is new, we insert it as `pending`, validate slot availability, create the appointment, update the key to `success`, and commit. This prevents double-booking if a patient's network drops and they retry. The pattern is identical whether the backend is Django, Flask, or FastAPI.

### Q4: How do you manage background jobs for appointment reminders?
**Answer:** I've used Celery with Redis as a broker in Python projects, and Kafka-based event streams at Loyal Solutions for async processing. For appointment reminders, when a booking is created, the API enqueues a reminder task with a countdown (e.g., 24 hours before the appointment). The worker picks up the task, queries the appointment from the database, and dispatches an SMS or email notification. For simpler fire-and-forget operations like sending a confirmation email, FastAPI's `BackgroundTasks` is sufficient. For reliability, Celery is better because it survives process restarts and supports retries with exponential backoff. The concept is the same as Java's `@Async` with Spring Boot's `TaskExecutor` — just different syntax.

### Q5: What's your experience with async programming, and how does it apply to a scheduling platform?
**Answer:** My async experience is primarily event-driven — Kafka streams at Loyal Solutions for real-time transaction reconciliation, where consumers process events without blocking the producer. FastAPI's async/await model is a natural extension: the event loop stays unblocked while waiting for database I/O, meaning other requests (like a patient filling out an online form) aren't stalled by a slow scheduling query. I'd use `asyncio.gather` for independent queries (fetching practitioner availability, patient history, and clinic hours in parallel) and sequential `await` when there are dependencies. The key insight is the same as Kafka: don't block on I/O when you can do other work.

### Q6: How do you handle database migrations in a production scheduling system?
**Answer:** I've used Flyway and Liquibase in Java/Spring Boot projects, and Alembic in Python projects — the concepts are identical. I follow a zero-downtime migration strategy: additive changes (new tables, new columns with defaults) are applied directly. Destructive changes (dropping columns) are done in phases — first deploy code that stops writing to the column, then run a migration to drop it. I never run downgrade migrations in production — instead, I write a forward migration that reverses the change. Before deploying, I test migrations against a copy of the production database. In CI, migrations run against a fresh PostgreSQL container to verify they apply cleanly.

### Q7: How do you implement role-based access control (RBAC) in a backend for a medical platform?
**Answer:** I've implemented RBAC in both Spring Boot (using `@PreAuthorize` annotations and Spring Security) and Django (using middleware and decorators). In FastAPI, I'd use dependency injection — a `get_current_user` dependency extracts the JWT, verifies it, and returns the user with their role. For protected endpoints, a `require_role(Role.PRACTITIONER)` dependency checks the role and raises `403 Forbidden` if insufficient. For fine-grained access (e.g., a practitioner can only see their own patients' notes), I add ownership checks in the service layer — filtering queries by `practitioner_id = current_user.id`. The pattern is the same across frameworks — just different syntax.

### Q8: How do you handle errors and validation in a Python backend?
**Answer:** In Django REST Framework, I used serializer validation and custom exception handlers. In FastAPI, Pydantic v2 handles request/response validation automatically, returning `422 Unprocessable Entity` with field-level errors. For business logic errors (e.g., "slot already booked"), I raise custom exceptions (`SlotConflictError`, `PatientNotFoundError`) caught by exception handlers registered via `@app.exception_handler`. Each handler returns a structured JSON response with `error_code`, `message`, and `details`. For unexpected errors, a global handler logs the full traceback to monitoring and returns a generic `500` without leaking stack traces. This is the same pattern I've used with Spring Boot's `@ControllerAdvice`.

---

## React, TypeScript & Frontend (Questions 9–16)

### Q9: How do you manage state in a scheduling dashboard?
**Answer:** I've used Redux and Context API in React projects at Red Ventures and Loyal Solutions. With Redux Toolkit, I create slices per domain — `appointmentsSlice`, `patientsSlice`, `practitionersSlice`. Each slice has `createAsyncThunk` for API calls, and `extraReducers` handle pending/fulfilled/rejected states. For the calendar view, the `appointmentsSlice` stores appointments keyed by date, so switching days is an O(1) lookup. I use memoized selectors (via `reselect`) to prevent unnecessary re-renders. For cross-slice interactions (e.g., booking an appointment updates both the calendar and the patient's history), I dispatch the thunk and let each slice's reducer respond independently. Bookem uses Redux — my experience aligns directly.

### Q10: How do you build a reusable appointment calendar component in React?
**Answer:** I build a `CalendarGrid` component that accepts `appointments`, `onSlotClick`, and `dateRange` props. Internally, it renders a time-slot grid (rows = time intervals, columns = days). For styling, I've used Bootstrap and Tailwind CSS in previous roles — Bookem uses Emotion (CSS-in-JS), which is a similar concept to styled-components I've worked with. I define base styles and compose variants using conditional props. The component is fully controlled — the parent owns the selected date and appointment state, making it predictable and testable. I'd ramp on Emotion quickly — the mental model is the same as any CSS-in-JS library.

### Q11: How do you handle optimistic updates in a React scheduling UI?
**Answer:** When a user drags an appointment to a new slot, I immediately update the Redux store to show the appointment in the new position (optimistic update). I then dispatch the API call to persist the change. If the API succeeds, I keep the update. If it fails (e.g., slot conflict), I dispatch a `revertAppointment` action that rolls the UI back to the original position and shows an error toast. I use Redux Toolkit's `prepare` callback to capture the previous state for rollback. This gives users instant feedback while maintaining data integrity. I've applied this pattern at Red Ventures for dashboard updates.

### Q12: What's new in React 19 that benefits a SaaS platform like Bookem?
**Answer:** React 19 introduces several features useful for EMR platforms: (1) **Actions** — form submission is simplified with `useActionState`, handling pending states and errors declaratively. (2) **The `use` hook** — allows reading async resources (like patient data) directly in components with Suspense boundaries. (3) **React Compiler** — automatically optimizes re-renders, reducing the need for manual `useMemo` and `useCallback`. (4) **Document Metadata** — `<title>` and `<meta>` tags can be rendered directly in components, useful for SEO on public booking pages. I've been following React 19's release and have hands-on experience with React 18 patterns that translate directly.

### Q13: How do you ensure type safety between a Python backend and React frontend?
**Answer:** I use the backend's schema definitions as the single source of truth. With FastAPI, Pydantic schemas generate an OpenAPI spec at `/openapi.json`. I use `openapi-typescript` to generate TypeScript types from that spec. When I add a new field to a Pydantic schema, the CI pipeline regenerates the TypeScript types, and the frontend compiler immediately flags any components that need updating. In previous roles with Django REST Framework, I used `drf-typescript` or manually maintained types — FastAPI's automatic OpenAPI generation is a significant improvement. This prevents runtime type mismatches between backend and frontend.

### Q14: How do you handle forms in a medical platform (e.g., patient intake forms)?
**Answer:** I use React Hook Form for performance (uncontrolled components, minimal re-renders) with Zod for schema validation. The Zod schema mirrors the backend's Pydantic schema. For complex medical forms with conditional fields (e.g., "if pregnant, show LMP date"), I use `useWatch` to react to field changes. I implement autosave by debouncing form changes and dispatching a `PATCH` request every few seconds. For POPIA compliance, I ensure no patient data is logged to the console or analytics — I use a custom `redactPII` middleware in the logging layer. I've built similar forms at Graphigem for data intake workflows.

### Q15: How do you test a React scheduling component?
**Answer:** I use React Testing Library for unit tests — rendering the `CalendarGrid` with mock appointments and asserting that slots render correctly. I test interactions by firing `click` events on slots and verifying the `onSlotClick` callback is called with the correct slot data. For E2E tests, I use Playwright — it launches a real browser, navigates to the scheduling page, creates an appointment through the UI, and verifies it appears on the calendar. I've used Cypress in previous roles (at Red Ventures and Loyal Solutions) — Playwright is Bookem's choice, and the API is similar. Playwright's multi-browser-context support is useful for testing concurrent booking scenarios.

### Q16: How do you optimize frontend performance for a large patient list?
**Answer:** I implement virtualization using `@tanstack/react-virtual` — only rendering the rows visible in the viewport, not all 10,000 patients. I use cursor-based pagination on the API (not offset-based, which is slow on large tables). On the frontend, I implement infinite scroll — loading the next page when the user scrolls near the bottom. I memoize expensive computations (like filtering by search term) with `useDeferredValue` (React 19) to keep the input responsive. For images (patient avatars), I use lazy loading with `loading="lazy"` and serve WebP format from a CDN. I've applied similar optimization patterns at Media24 for high-traffic content platforms with Redis caching.

---

## PostgreSQL, Schema Design & Migrations (Questions 17–22)

### Q17: Design a database schema for a doctor's appointment system.
**Answer:** I design the following core tables:
- `practitioners` (id, name, specialization, email, active)
- `patients` (id, name, date_of_birth, email, phone, id_number_encrypted)
- `appointments` (id, patient_id FK, practitioner_id FK, start_time, end_time, status enum, reason text, created_at)
- `clinical_notes` (id, appointment_id FK, practitioner_id FK, note_text_encrypted, icd10_code, created_at)
- `practice_hours` (id, practitioner_id FK, day_of_week, start_time, end_time)
- `appointment_slots` (id, practitioner_id FK, start_time, end_time, is_available boolean)

I add a composite index on `appointments(practitioner_id, start_time)` for fast availability queries. Patient PII (ID numbers) is encrypted at the application layer. An `audit_log` append-only table tracks every read/write of patient records for POPIA compliance. I've designed similar schemas for lottery ticketing at SymfonySL (time slots, capacity, concurrent transactions) and payment systems at Ole!Connect (transaction records, audit trails).

### Q18: How do you prevent double-booking at the database level?
**Answer:** I use a PostgreSQL exclusion constraint with a GiST index on the time range. First, install `btree_gist` extension. Then:
```sql
ALTER TABLE appointments ADD CONSTRAINT no_overlap
  EXCLUDE USING gist (practitioner_id WITH =, tsrange(start_time, end_time) WITH &&)
  WHERE (status IN ('scheduled', 'confirmed'));
```
This guarantees at the database level that no two active appointments for the same practitioner can overlap. Even if two concurrent API requests try to book the same slot, the database rejects one with a constraint violation. The application catches this and returns a user-friendly error. I've dealt with similar concurrency issues at Dimension Data — diagnosing table locks and race conditions under peak traffic using `EXPLAIN ANALYZE` and APM tools.

### Q19: How do you use EXPLAIN ANALYZE to debug a slow query?
**Answer:** I run `EXPLAIN ANALYZE SELECT * FROM appointments WHERE practitioner_id = ? AND start_time >= ? AND start_time < ? ORDER BY start_time`. If I see a `Seq Scan`, the index isn't being used. I check if a composite index exists on `(practitioner_id, start_time)`. If it exists but isn't used, I check if planner estimates are off — this can happen after bulk data loads. I run `ANALYZE appointments` to update statistics. If the query joins with `patients` and `clinical_notes`, I check for missing foreign key indexes. I've done this across multiple roles — at Graphigem I resolved database contention during peak reporting cycles, and at Dimension Data I diagnosed table locks under high traffic.

### Q20: How do you handle Alembic migrations in a team environment?
**Answer:** I follow a strict workflow honed from using Flyway/Liquibase in Java teams: (1) Never edit a migration after it's merged to main — write a new migration to reverse it. (2) Always run `alembic revision --autogenerate` and manually review the generated script — autogenerate can miss constraints or enum changes. (3) Name migrations descriptively. (4) In CI, migrations run against a fresh database to verify they apply cleanly. (5) If two developers create migrations simultaneously, the second to merge rebases and updates the `down_revision` to chain properly. (6) For production deployments, I run `alembic upgrade head` as a pre-deployment step before the new application code starts.

### Q21: How do you store and query JSONB data in PostgreSQL for flexible clinical notes?
**Answer:** I add a `metadata JSONB` column to the `clinical_notes` table for semi-structured data (e.g., vital signs, custom form responses). I create a GIN index: `CREATE INDEX idx_clinical_notes_metadata ON clinical_notes USING gin(metadata)`. This allows efficient queries like `WHERE metadata @> '{"blood_pressure": "120/80"}'`. For known, frequently-queried fields, I promote them to dedicated columns via migration. I avoid storing PII in JSONB — that goes in encrypted columns. I've used PostgreSQL JSONB at Graphigem for flexible application configurations and at Red Ventures for storing varied transaction metadata.

### Q22: How do you implement soft deletes for patient records under POPIA?
**Answer:** I add a `deleted_at TIMESTAMPTZ` column to the `patients` table. When a patient requests data deletion (POPIA right to erasure), I set `deleted_at = now()` rather than executing a hard `DELETE`. All queries add `WHERE deleted_at IS NULL` — I enforce this at the ORM level using a query filter in the base model. For actual data destruction after the retention period, I run a scheduled job that hard-deletes records where `deleted_at < now() - interval '90 days'`, ensuring backups are also rotated. The audit log retains anonymized references (patient_id replaced with a hash) for compliance evidence. I've implemented similar append-only audit patterns at Ole!Connect for financial transaction records.

---

## POPIA Compliance & Healthcare (Questions 23–26)

### Q23: What is POPIA and how does it impact your architecture decisions?
**Answer:** POPIA (Protection of Personal Information Act) is South Africa's data protection law, similar to GDPR. It requires: (1) **Lawful processing** — patient consent must be recorded with timestamp and scope. (2) **Data minimization** — only collect data needed for the medical purpose. (3) **Security safeguards** — encryption at rest and in transit, access controls, audit logs. (4) **Retention** — data must be destroyed after the retention period. (5) **Right to access and correction** — patients can request their data and corrections. I implement these by: encrypting PII at the application layer, maintaining an append-only audit log of all patient data access, implementing RBAC with least-privilege, and building a consent management table. My audit logging experience at Ole!Connect for financial transactions translates directly.

### Q24: How do you implement audit logging for POPIA compliance?
**Answer:** I create an `audit_log` append-only table: `(id, actor_id, action, resource_type, resource_id, timestamp, ip_address, user_agent, metadata)`. Every API handler that reads or writes patient data calls an `audit_log()` function in the service layer, recording who accessed what, when, and from where. The table is never updated or deleted — I enforce this at the database level by revoking `UPDATE` and `DELETE` permissions from the application user. For high-volume audit writes, I batch them via a background queue to avoid blocking the main request. I implemented a similar audit system at Ole!Connect where every financial transaction was logged with full audit trails — the pattern is identical, just different data.

### Q25: How do you handle patient consent management in a scheduling platform?
**Answer:** I create a `patient_consents` table: `(id, patient_id, consent_type, granted_at, revoked_at, ip_address, version)`. When a patient books online, they must accept the privacy policy — I record the consent with the exact version of the policy text, timestamp, and IP address. If a patient revokes consent, I set `revoked_at` and prevent new appointments. For clinical notes, practitioners must verify consent is active before writing. I display consent status prominently in the practitioner dashboard — a green badge means active, red means revoked or expired. This is similar to the terms-of-service acceptance flows I've built at Graphigem and Henley & Partners.

### Q26: How do you ensure data encryption at rest for patient records?
**Answer:** I use a multi-layer approach: (1) **Disk-level encryption** — LUKS on the database server's storage volume. (2) **Column-level encryption** — sensitive PII (ID numbers, medical records) is encrypted using AES-256-GCM at the application layer before insertion, using keys stored in a vault (e.g., AWS KMS or HashiCorp Vault). (3) **Database TDE** — if using a managed PostgreSQL service that supports Transparent Data Encryption, I enable it. (4) **Backup encryption** — all backups are encrypted with separate keys. The encryption keys are rotated quarterly and access is logged. I've worked with AWS IAM and encryption configurations at Red Ventures and Graphigem for cloud-hosted applications.

---

## CI/CD, Docker & Kubernetes (Questions 27–30)

### Q27: How do you set up a GitHub Actions CI pipeline for a full-stack monorepo?
**Answer:** I create a `ci.yml` workflow triggered on pull requests. It runs parallel jobs: `backend-tests` (sets up Python, installs deps, starts a PostgreSQL service container, runs migrations, runs pytest with coverage) and `frontend-tests` (sets up Node with pnpm, runs `tsc --noEmit` for type checking, runs unit tests, runs Playwright E2E against a Docker Compose stack). The E2E job depends on both test jobs passing. Coverage reports are uploaded to Codecov. The workflow caches pip and pnpm dependencies. I've set up similar pipelines with GitLab CI at Dimension Data and Azure DevOps at Loyal Solutions — GitHub Actions follows the same YAML-based workflow pattern.

### Q28: How do you configure a self-hosted GitHub Actions runner for a healthcare SaaS?
**Answer:** I provision a dedicated Linux VM (not shared with other projects). I install the GitHub Actions runner, Docker Engine, kubectl, Python, Node, and Playwright system dependencies. I register the runner with labels (`linux`, `bookem`). I run it as a systemd service under a dedicated `github-runner` user (not root). Network egress is restricted to GitHub and the container registry. KUBECONFIG for staging/prod is stored as GitHub Actions encrypted secrets — never on disk. I rotate the runner registration token quarterly and monitor runner health. I've managed Linux server environments at Ole!Connect and Graphigem, including configuring firewalls, access policies, and service hardening.

### Q29: How do you deploy a full-stack application to Kubernetes?
**Answer:** I build separate Docker images for backend and frontend. The backend runs the application server with a separate worker deployment for background jobs. The frontend serves the built static files via nginx. I define Kubernetes Deployments, Services, and Ingress resources. For the database, I use a managed PostgreSQL service (not in-cluster). I configure horizontal pod autoscaling for the backend based on CPU and request latency. Secrets (DATABASE_URL, REDIS_URL, JWT_SECRET) are stored in Kubernetes Secrets, mounted as environment variables. Deployments use rolling updates with `maxSurge=1, maxUnavailable=0` for zero downtime. I've worked with Docker and Kubernetes at Red Ventures and Loyal Solutions for containerized microservice deployments.

### Q30: How do you implement a safe rollback strategy for production deployments?
**Answer:** I use Kubernetes rolling updates with a `rollout status` check. If the rollout fails (pods crash or readiness probes fail), Kubernetes automatically rolls back to the previous replica set. For database migrations, I only deploy forward-compatible migrations — the new code works with both the old and new schema. If a migration breaks something, I write a forward migration to reverse it (never run downgrade in production). I also implement a GitHub Actions manual approval gate for production deployments — the release is built and staged, but a human must click "Approve" before it deploys. I maintain the last 3 deployment versions in the container registry for quick `kubectl set image` rollbacks. I've followed this pattern at Loyal Solutions with Azure DevOps release gates.
