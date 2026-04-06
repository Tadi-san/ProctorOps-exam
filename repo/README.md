# Eagle Exam Ops Platform

## Startup
1. Optional: copy the env template if you want to override the built-in defaults:
   - `cp .env.example .env` (or `Copy-Item .env.example .env` on PowerShell)
2. Start database + backend + frontend:
   - `docker compose up --build`
3. The `seed` service runs automatically during Docker startup and creates baseline users/sample data.
4. API base URL:
   - `http://localhost:8000/api/v1`
5. Frontend URL:
   - `http://localhost:8080`

## Authentication Flow
- Login via `POST /api/v1/auth/login` to obtain:
  - `jwt`
  - `session_id`
- Protected routes accept either auth mode:
  - `Authorization: Bearer <jwt>` (JWT mode), or
  - `x-session-id: <session_id>` (session mode), or
  - both headers together.
- Role is derived only from verified JWT claims and active session data.
- Client-provided role headers are ignored in all protected paths.

## Service Map
- `backend` (Rocket): API, JWT+session guard, RBAC checks, object-level authorization, audit logging, reporting, print/export flows.
- `frontend` (Dioxus web): login against backend API, dashboard/reports fetch, candidate listing, session create, and output generation.
- `db` (MySQL): persistence for auth, sessions, candidates, rooms, sessions, assets, attachments, merges, template versions, print outputs, message drafts, and audit logs.

## Login Credentials (Seeded by `backend/src/bin/seed.rs`)
- Admin: `admin_local / AdminPass#2026!`
- Coordinator: `coord_local / CoordPass#2026!`
- Proctor: `proctor_local / ProctorPass#2026!`
- Auditor: `auditor_local / AuditorPass#2026!`

## Key Functional Areas
- CRUD endpoints for `users`, `candidates`, `rooms`, `sessions`, `assets` with owner scoping and admin override.
- Template-driven validation on create/update flows:
  - `candidate-registration` (candidates)
  - `room-config` (rooms)
  - session `template_name` snapshots (sessions)
  - `proctor-profile` (proctor user creation/role updates)
- Operations & Reporting Center endpoints:
  - seat utilization
  - near-expiry alerts (30 days)
  - incident rates
  - return rates (by session)
  - materials inventory
  - in-app operations alerts
  - pagination/sorting/filtering support
- Printing/Output:
  - Admit Cards, Seating Charts, Door Signs, Proctor Packet, Summary Report
  - Test Print watermark
  - Final Print session lock
  - Final Print role policy: `Admin`, `Coordinator`, and `Proctor` are allowed
  - Proctor print authorization is assignment-based for non-owner sessions:
    - assign via `POST /api/v1/sessions/{id}/assignments` (Admin/Coordinator)
  - Template lock endpoint: `POST /api/v1/templates/{id}/lock`
- Exports:
  - CSV, Excel-compatible SpreadsheetML, and PDF data-URI outputs generated server-side from report queries
  - Supported report keys: `seat_utilization`, `near_expiry_assets`, `incident_rates`, `return_rates`, `materials_inventory`, `operations_alerts`
- Attachments:
  - `/api/v1/attachments` with file size/type/count policy and SHA-256 dedupe
- Message Draft exporter:
  - stores SMS/Email drafts only; no external delivery

## Tests
- Compile all backend tests (fast verification):
  - `cargo test -p backend --tests --no-run`
- Non-Docker MySQL preflight for integration tests:
  - Ensure local MySQL is running and reachable on your DSN.
  - Set `TEST_DATABASE_URL` (preferred) or `DATABASE_URL`, for example:
    - PowerShell: `$env:TEST_DATABASE_URL="mysql://eagle:<password>@localhost:3306/eagle_exam"`
  - Verify connectivity quickly:
    - `cargo test -p backend --test api_auth_tests protected_with_invalid_token_returns_401 -- --nocapture`
  - If preflight fails, fix DB host/port/user/password first; integration tests create/drop an isolated temporary DB per run.
- Run all backend tests (requires reachable MySQL via `DATABASE_URL`/`TEST_DATABASE_URL`):
  - `cargo test -p backend --tests`
- Frontend compile check:
  - `cargo check -p frontend`
# ProctorOps-Exam-Administration
# ProctorOps
