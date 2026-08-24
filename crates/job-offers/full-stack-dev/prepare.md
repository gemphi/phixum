# Preparation Guide — Bookem Doctor's Appointment System

This guide covers the full local development environment setup, system architecture, CI/CD pipeline, and GitHub Actions runner configuration for building a POPIA-compliant doctor's appointment and EMR SaaS platform using Bookem's tech stack.

---

## 1. Tech Stack Overview

| Layer        | Technology                                    |
|--------------|-----------------------------------------------|
| Backend      | Python 3.12+, FastAPI, SQLAlchemy async, asyncpg |
| Database     | PostgreSQL 16, Alembic migrations             |
| Frontend     | React 19, TypeScript, Redux Toolkit, Emotion  |
| Testing      | pytest, Playwright, pytest-asyncio            |
| Containers   | Docker, Docker Compose, Kubernetes            |
| CI/CD        | GitHub Actions (self-hosted runner)           |
| Compliance   | POPIA (Protection of Personal Information Act)|

---

## 2. Prerequisites — System Installation

### 2.1 Python 3.12+

```bash
# Ubuntu/WSL
sudo add-apt-repository ppa:deadsnakes/ppa
sudo apt update
sudo apt install python3.12 python3.12-venv python3.12-dev

# macOS (Homebrew)
brew install python@3.12

# Verify
python3.12 --version
```

### 2.2 Node.js 20 LTS & pnpm

```bash
# Using nvm
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.40.0/install.sh | bash
nvm install 20
nvm use 20

# Install pnpm (preferred for monorepo)
npm install -g pnpm

# Verify
node --version  # v20.x.x
pnpm --version
```

### 2.3 PostgreSQL 16

```bash
# Ubuntu/WSL
sudo sh -c 'echo "deb https://apt.postgresql.org/pub/repos/apt $(lsb_release -cs)-pgdg main" > /etc/apt/sources.list.d/pgdg.list'
curl -fsSL https://www.postgresql.org/media/keys/ACCC4CF8.asc | sudo gpg --dearmor -o /etc/apt/trusted.gpg.d/postgresql.gpg
sudo apt update
sudo apt install postgresql-16 postgresql-contrib-16

# macOS
brew install postgresql@16

# Start service
sudo systemctl start postgresql
sudo systemctl enable postgresql

# Verify
psql --version
```

### 2.4 Docker & Docker Compose

```bash
# Ubuntu/WSL
curl -fsSL https://get.docker.com | sudo bash
sudo usermod -aG docker $USER
newgrp docker

# Docker Compose v2 (plugin)
sudo apt install docker-compose-plugin

# Verify
docker --version
docker compose version
```

### 2.5 Kubernetes (kubectl + minikube for local)

```bash
# kubectl
curl -LO "https://dl.k8s.io/release/$(curl -L -s https://dl.k8s.io/release/stable.txt)/bin/linux/amd64/kubectl"
sudo install -o root -g root -m 0755 kubectl /usr/local/bin/kubectl

# minikube (local cluster)
curl -LO https://storage.googleapis.com/minikube/releases/latest/minikube-linux-amd64
sudo install minikube-linux-amd64 /usr/local/bin/minikube
minikube start --driver=docker

# Verify
kubectl version --client
minikube status
```

### 2.6 Playwright (E2E Testing)

```bash
# Installed as dev dependency in frontend project
pnpm add -D @playwright/test
npx playwright install --with-deps
```

---

## 3. Project Structure

```
bookem/
├── backend/
│   ├── app/
│   │   ├── main.py              # FastAPI entrypoint
│   │   ├── core/
│   │   │   ├── config.py        # Settings (env-based)
│   │   │   ├── database.py      # Async SQLAlchemy engine
│   │   │   └── security.py      # POPIA-compliant auth
│   │   ├── models/
│   │   │   ├── practitioner.py
│   │   │   ├── patient.py
│   │   │   ├── appointment.py
│   │   │   └── clinical_note.py
│   │   ├── schemas/             # Pydantic v2 schemas
│   │   ├── api/
│   │   │   ├── v1/
│   │   │   │   ├── appointments.py
│   │   │   │   ├── patients.py
│   │   │   │   ├── practitioners.py
│   │   │   │   └── billing.py
│   │   ├── services/            # Business logic layer
│   │   │   ├── scheduling.py
│   │   │   ├── notifications.py
│   │   │   └── billing.py
│   │   └── workers/             # Background queue consumers
│   │       ├── reminder_worker.py
│   │       └── form_processor.py
│   ├── alembic/                 # Database migrations
│   ├── tests/
│   ├── pyproject.toml
│   └── Dockerfile
├── frontend/
│   ├── src/
│   │   ├── app/                 # Redux store setup
│   │   ├── features/
│   │   │   ├── appointments/
│   │   │   ├── patients/
│   │   │   ├── calendar/
│   │   │   ├── clinical-notes/
│   │   │   └── billing/
│   │   ├── components/          # Shared UI components (Emotion)
│   │   ├── services/            # API client layer
│   │   └── hooks/
│   ├── tests/
│   ├── package.json
│   └── Dockerfile
├── .github/
│   └── workflows/
│       ├── ci.yml               # Lint + test on PR
│       ├── deploy-staging.yml   # Auto-deploy on merge to staging
│       └── deploy-production.yml # Manual deploy on release
├── docker-compose.yml
├── docker-compose.prod.yml
└── Makefile
```

---

## 4. Backend Setup — FastAPI + SQLAlchemy Async

### 4.1 Create Virtual Environment & Install Dependencies

```bash
cd backend
python3.12 -m venv .venv
source .venv/bin/activate

# pyproject.toml (using uv or pip)
pip install fastapi uvicorn[standard] sqlalchemy[asyncio] asyncpg alembic pydantic pydantic-settings python-jose passlib[bcrypt] celery redis pytest pytest-asyncio httpx
```

### 4.2 Async Database Engine (`core/database.py`)

```python
from sqlalchemy.ext.asyncio import create_async_engine, async_sessionmaker, AsyncSession
from core.config import settings

engine = create_async_engine(
    settings.DATABASE_URL,  # postgresql+asyncpg://user:pass@localhost:5432/bookem
    echo=False,
    pool_size=20,
    max_overflow=10,
)

AsyncSessionLocal = async_sessionmaker(engine, class_=AsyncSession, expire_on_commit=False)

async def get_db() -> AsyncSession:
    async with AsyncSessionLocal() as session:
        yield session
```

### 4.3 Appointment Domain Model

```python
from sqlalchemy import Column, String, DateTime, ForeignKey, Enum, Text
from sqlalchemy.dialects.postgresql import UUID
from sqlalchemy.orm import relationship
import uuid

class Appointment(Base):
    __tablename__ = "appointments"
    id = Column(UUID(as_uuid=True), primary_key=True, default=uuid.uuid4)
    patient_id = Column(UUID(as_uuid=True), ForeignKey("patients.id"), nullable=False)
    practitioner_id = Column(UUID(as_uuid=True), ForeignKey("practitioners.id"), nullable=False)
    start_time = Column(DateTime(timezone=True), nullable=False)
    end_time = Column(DateTime(timezone=True), nullable=False)
    status = Column(Enum("scheduled", "confirmed", "completed", "cancelled", "no_show"), default="scheduled")
    reason = Column(Text)
    clinical_note_id = Column(UUID(as_uuid=True), ForeignKey("clinical_notes.id"), nullable=True)
```

### 4.4 Alembic Migration Setup

```bash
alembic init alembic
# Edit alembic/env.py to use async engine
alembic revision --autogenerate -m "create appointments table"
alembic upgrade head
```

### 4.5 Run Backend

```bash
uvicorn app.main:app --reload --host 0.0.0.0 --port 8000
# Docs at http://localhost:8000/docs
```

---

## 5. Frontend Setup — React 19 + TypeScript + Redux

### 5.1 Scaffold

```bash
cd frontend
pnpm create vite@latest . --template react-ts
pnpm install
pnpm add @reduxjs/toolkit react-redux @emotion/styled @emotion/react
pnpm add react-big-calendar date-fns
pnpm add axios
pnpm add -D @playwright/test @testing-library/react @testing-library/jest-dom
```

### 5.2 Redux Store (Appointment Slice)

```typescript
// features/appointments/appointmentsSlice.ts
import { createSlice, createAsyncThunk } from '@reduxjs/toolkit';
import { apiClient } from '../../services/apiClient';

export const fetchAppointments = createAsyncThunk(
  'appointments/fetch',
  async (dateRange: { start: string; end: string }) => {
    const resp = await apiClient.get('/api/v1/appointments', { params: dateRange });
    return resp.data;
  }
);

const appointmentsSlice = createSlice({
  name: 'appointments',
  initialState: { items: [], status: 'idle', error: null },
  reducers: {},
  extraReducers: (builder) => {
    builder
      .addCase(fetchAppointments.pending, (s) => { s.status = 'loading'; })
      .addCase(fetchAppointments.fulfilled, (s, action) => { s.items = action.payload; s.status = 'succeeded'; })
      .addCase(fetchAppointments.rejected, (s, action) => { s.status = 'failed'; s.error = action.error.message; });
  },
});
export default appointmentsSlice.reducer;
```

### 5.3 Run Frontend

```bash
pnpm dev  # Vite dev server at http://localhost:5173
```

---

## 6. Docker Compose — Full Local Stack

```yaml
# docker-compose.yml
version: "3.9"
services:
  db:
    image: postgres:16-alpine
    environment:
      POSTGRES_DB: bookem
      POSTGRES_USER: bookem
      POSTGRES_PASSWORD: bookem_dev
    ports: ["5432:5432"]
    volumes: ["pgdata:/var/lib/postgresql/data"]

  redis:
    image: redis:7-alpine
    ports: ["6379:6379"]

  backend:
    build: ./backend
    command: uvicorn app.main:app --host 0.0.0.0 --port 8000
    environment:
      DATABASE_URL: postgresql+asyncpg://bookem:bookem_dev@db:5432/bookem
      REDIS_URL: redis://redis:6379/0
    ports: ["8000:8000"]
    depends_on: [db, redis]

  worker:
    build: ./backend
    command: celery -A app.workers.celery_app worker --loglevel=info
    environment:
      DATABASE_URL: postgresql+asyncpg://bookem:bookem_dev@db:5432/bookem
      REDIS_URL: redis://redis:6379/0
    depends_on: [db, redis]

  frontend:
    build: ./frontend
    ports: ["5173:5173"]
    depends_on: [backend]

volumes:
  pgdata:
```

```bash
docker compose up --build
```

---

## 7. CI/CD Pipeline — GitHub Actions

### 7.1 CI Workflow (`.github/workflows/ci.yml`)

```yaml
name: CI
on:
  pull_request:
    branches: [main, staging]

jobs:
  backend-tests:
    runs-on: [self-hosted, linux]
    services:
      postgres:
        image: postgres:16-alpine
        env:
          POSTGRES_DB: bookem_test
          POSTGRES_USER: bookem
          POSTGRES_PASSWORD: bookem_test
        ports: ["5432:5432"]
        options: >-
          --health-cmd pg_isready
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with:
          python-version: "3.12"
      - name: Install deps
        run: |
          pip install -e ".[dev]"
      - name: Run migrations
        env:
          DATABASE_URL: postgresql+asyncpg://bookem:bookem_test@localhost:5432/bookem_test
        run: alembic upgrade head
      - name: pytest
        env:
          DATABASE_URL: postgresql+asyncpg://bookem:bookem_test@localhost:5432/bookem_test
        run: pytest --cov=app --cov-report=xml
      - name: Upload coverage
        uses: codecov/codecov-action@v4

  frontend-tests:
    runs-on: [self-hosted, linux]
    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
        with: { version: 9 }
      - uses: actions/setup-node@v4
        with:
          node-version: "20"
          cache: pnpm
          cache-dependency-path: frontend/pnpm-lock.yaml
      - name: Install deps
        working-directory: frontend
        run: pnpm install --frozen-lockfile
      - name: Type check
        working-directory: frontend
        run: pnpm tsc --noEmit
      - name: Unit tests
        working-directory: frontend
        run: pnpm test -- --coverage

  e2e-tests:
    runs-on: [self-hosted, linux]
    needs: [backend-tests, frontend-tests]
    steps:
      - uses: actions/checkout@v4
      - name: Start stack
        run: docker compose up -d --build
      - name: Install Playwright
        working-directory: frontend
        run: npx playwright install --with-deps
      - name: Run Playwright
        working-directory: frontend
        run: npx playwright test
      - name: Tear down
        if: always()
        run: docker compose down
```

### 7.2 Deploy Staging (`.github/workflows/deploy-staging.yml`)

```yaml
name: Deploy Staging
on:
  push:
    branches: [staging]

jobs:
  deploy:
    runs-on: [self-hosted, linux]
    steps:
      - uses: actions/checkout@v4
      - name: Build & tag images
        run: |
          docker build -t bookem-backend:staging ./backend
          docker build -t bookem-frontend:staging ./frontend
      - name: Push to registry
        env:
          REGISTRY: ghcr.io
          TOKEN: ${{ secrets.GITHUB_TOKEN }}
        run: |
          echo "$TOKEN" | docker login ghcr.io -u ${{ github.actor }} --password-stdin
          docker tag bookem-backend:staging ghcr.io/${{ github.repository }}/backend:staging
          docker tag bookem-frontend:staging ghcr.io/${{ github.repository }}/frontend:staging
          docker push ghcr.io/${{ github.repository }}/backend:staging
          docker push ghcr.io/${{ github.repository }}/frontend:staging
      - name: Deploy to K8s staging
        env:
          KUBECONFIG: ${{ secrets.KUBECONFIG_STAGING }}
        run: |
          kubectl set image deployment/bookem-backend backend=ghcr.io/${{ github.repository }}/backend:staging -n bookem-staging
          kubectl set image deployment/bookem-frontend frontend=ghcr.io/${{ github.repository }}/frontend:staging -n bookem-staging
          kubectl rollout status deployment/bookem-backend -n bookem-staging
          kubectl rollout status deployment/bookem-frontend -n bookem-staging
```

### 7.3 Deploy Production (`.github/workflows/deploy-production.yml`)

```yaml
name: Deploy Production
on:
  release:
    types: [published]

jobs:
  deploy:
    runs-on: [self-hosted, linux]
    environment: production
    steps:
      - uses: actions/checkout@v4
      - name: Build & push production images
        env:
          REGISTRY: ghcr.io
          TOKEN: ${{ secrets.GITHUB_TOKEN }}
        run: |
          echo "$TOKEN" | docker login ghcr.io -u ${{ github.actor }} --password-stdin
          docker build -t ghcr.io/${{ github.repository }}/backend:${{ github.event.release.tag_name }} ./backend
          docker build -t ghcr.io/${{ github.repository }}/frontend:${{ github.event.release.tag_name }} ./frontend
          docker push ghcr.io/${{ github.repository }}/backend:${{ github.event.release.tag_name }}
          docker push ghcr.io/${{ github.repository }}/frontend:${{ github.event.release.tag_name }}
      - name: Deploy to K8s production
        env:
          KUBECONFIG: ${{ secrets.KUBECONFIG_PRODUCTION }}
        run: |
          kubectl set image deployment/bookem-backend backend=ghcr.io/${{ github.repository }}/backend:${{ github.event.release.tag_name }} -n bookem-prod
          kubectl set image deployment/bookem-frontend frontend=ghcr.io/${{ github.repository }}/frontend:${{ github.event.release.tag_name }} -n bookem-prod
          kubectl rollout status deployment/bookem-backend -n bookem-prod
          kubectl rollout status deployment/bookem-frontend -n bookem-prod
```

---

## 8. Self-Hosted GitHub Actions Runner Setup

### 8.1 Register Runner

```bash
# On the self-hosted runner machine (Linux)
mkdir actions-runner && cd actions-runner
# Download the runner package (replace with your org/repo URL token)
curl -o actions-runner-linux-x64-2.317.0.tar.gz -L \
  https://github.com/actions/runner/releases/download/v2.317.0/actions-runner-linux-x64-2.317.0.tar.gz
tar xzf actions-runner-linux-x64-2.317.0.tar.gz

# Configure (token from GitHub repo Settings > Actions > Runners > New self-hosted runner)
./config.sh --url https://github.com/YOUR_ORG/bookem --token YOUR_TOKEN \
  --name bookem-runner --labels linux --work _work

# Install as systemd service
sudo ./svc.sh install
sudo ./svc.sh start
```

### 8.2 Required Runner Tools

```bash
# Ensure these are installed on the runner host:
# - Docker Engine + Compose v2
# - kubectl (with kubeconfig for staging & prod clusters)
# - Python 3.12
# - Node.js 20 + pnpm
# - Playwright system dependencies
sudo npx playwright install-deps
```

### 8.3 Runner Security Hardening

- Run the runner service under a dedicated `github-runner` user (not root)
- Restrict network egress to GitHub + your container registry only
- Store KUBECONFIG secrets as GitHub Actions encrypted secrets (never on disk)
- Rotate the runner registration token quarterly

---

## 9. POPIA Compliance Checklist

- [ ] All patient data encrypted at rest (PostgreSQL TDE or disk-level LUKS)
- [ ] TLS 1.3 enforced on all API endpoints and frontend
- [ ] Role-based access control (RBAC) — practitioner vs receptionist vs admin
- [ ] Audit log table (append-only) tracking every read/write of patient records
- [ ] Data retention policy implemented (auto-purge after retention period)
- [ ] Patient consent records stored with timestamp and IP
- [ ] Session timeout after 15 minutes of inactivity
- [ ] Password policy: bcrypt, minimum 12 characters, 2FA optional
- [ ] Backup encryption with offsite replication
- [ ] POPIA Information Officer designated and documented

---

## 10. Quick Start Checklist

```bash
# 1. Clone & enter project
git clone git@github.com:YOUR_ORG/bookem.git && cd bookem

# 2. Start infrastructure
docker compose up -d

# 3. Backend: install & migrate
cd backend && python3.12 -m venv .venv && source .venv/bin/activate
pip install -e ".[dev]"
alembic upgrade head
uvicorn app.main:app --reload

# 4. Frontend: install & run
cd ../frontend && pnpm install && pnpm dev

# 5. Run tests
cd ../backend && pytest
cd ../frontend && pnpm test && npx playwright test

# 6. Full CI simulation
docker compose up --build -d
npx playwright test
docker compose down
```
