# Mantiq — Project Blueprint (Data & Control Planes)

> **Purpose:** This README is a complete starter guide for a brand-new repo. It documents the architecture, “why” behind each piece, and concrete local & cloud setups.  
> **Rename-able:** You’ll see the placeholder name **Mantiq** for the CLI and services. Replace it with your preferred product name when you scaffold.

---

## 1) One-line vision

Natural language → **IR JSON** → optional GUI edits → **plan & apply** → a live system with data models, secure storage, auth, and durable workflows—extensible through **WASM actions**.

---

## 2) High-level architecture

```
                    ┌──────────────────────── Control Plane ────────────────────────┐
                    │                                                               │
  Dev / CI          │  IR Designer (AI)   Planner/Validator   Admin UI & IR API     │
   commits  ───────▶│     (local/CI)   →  (plan/apply jobs)  + Control API (REST)   │
    IR JSON         │                                                               │
                    └───────────────────────────────────────────────────────────────┘
                                         │
                                         │ publishes IR plan + artifacts (digests)
                                         ▼
                    ┌──────────────────────── Data Plane ───────────────────────────┐
                    │  Ingress/LB                                                 │
   Users/Clients ──▶│  api-gateway  ←→  kernel  ←→  nats (JetStream)               │
                    │                      │         ▲                             │
                    │                      ▼         │                             │
                    │                runner + wasm-sidecar (per pod)               │
                    │                 (sticky execution, step fusion)              │
                    │                      │                                      │
                    │                Postgres, Object Storage (managed)            │
                    │             Otel collector, External Secrets, NetPol         │
                    └──────────────────────────────────────────────────────────────┘
```

- **Control plane**: tiny surface area that validates IR, computes **plans**, runs **migrations** as Jobs, and exposes a small Admin UI/API. All as cli commands. 
- **Data plane**: The actual application running as docker-compose for local environments OR k8s for production environments. The data plane serves traffic and runs workflows. Uses **runner + WASM sidecar** to keep per-action overhead ~sub-millisecond.

---

## 4) The IR (Intermediate Representation)

**Goals:** declarative, diff-able, portable (local SQLite/disk ↔ cloud Postgres/S3), capability-scoped.

**Top-level shape (v1):**
(This is just an example)
```json
{
  "version": "1.0",
  "project": { "name": "sample", "env": "dev" },
  "models": [
    {
      "name": "Item",
      "table": "items",
      "fields": [
        { "name": "id", "type": "uuid", "pk": true },
        { "name": "title", "type": "string", "index": true },
        { "name": "file", "type": "file", "bucket": "assets" }
      ],
    }
  ],
  "storage": [{ "bucket": "assets", "public": false, "lifecycle": { "transitionAfterDays": 90, "to": "cold" } }],
  "secrets": [{ "name": "SLACK_TOKEN", "source": "env:SLACK_TOKEN" }],
  "workflows": [
    {
      "name": "process_item",
      "trigger": { "type": "db.insert", "model": "Item" },
      "steps": [
        { "id": "thumb", "action": "pkg.image.thumb", "input": { "path": "{{new.file.path}}" } },
        { "id": "notify", "action": "builtin.notify", "input": { "channel": "ops" } }
      ],
      "retry": { "strategy": "exponential", "max_attempts": 5 }
    }
  ],
  "actions": [
    {
      "name": "pkg.image.thumb",
      "type": "wasm",
      "module": "oci://registry/wasm/thumb@sha256:...",
      "capabilities": ["fs.temp","http.fetch"],
      "input": { "path": "file" },
      "output": { "path": "file" },
      "limits": { "cpu_ms": 20000, "mem_mb": 256 }
    }
  ],
}
```

**Compiler emits:**
- SQL schema + indexes + RLS policies
- Storage/bucket configs
- Workflow graphs (versioned)
- Typed client SDKs (optional)
- Deploy config stubs (Compose/K8s values)

---

## 5) Control plane (what, why, how)

**Components**
- `control-api` (Deployment): Admin UI + IR validation endpoints.
- `planner` (Job, ephemeral): runs on `mantiq apply` to compute plan & execute migrations.
- `ir-registry` (optional, Deployment): local cache/proxy for OCI artifacts (containers/WASM).
- `otel-collector` (Deployment): telemetry fan-out.

**Why this split**
- Keep the thing that **changes the system** (planner/apply) as a short-lived **Job**. Safer, auditable, and easy to roll back.
- Small always-on surface (control-api), everything else on demand.

**K8s resources (minimal)**
- Deployments: `control-api`, `otel-collector` (+ `ir-registry` if you want)
- Jobs: one per apply (e.g., `planner-apply-<timestamp>`)
- Services: ClusterIP for internal, Ingress for `control-api`
- ExternalSecrets: OIDC creds, registry creds, DB admin DSN (for migrations)

**Lifecycle**
1. Dev/CI updates `mantiq.json`.
2. `mantiq plan` → show SQL/storage/policy/workflow diffs.
3. `mantiq apply` → creates **planner Job**:
   - run SQL migrations transactionally
   - update buckets/policies
   - publish workflow versions to data plane
4. control-api reports status; CI gates promotion.

---

## 6) Data plane (what, why, how)

**Core Deployments**
- `api-gateway`  
  *Public front door.* Auth, RLS enforcement, REST/WS. HPA on CPU/latency (e.g., 2–20).
- `kernel`  
  *Workflow brain.* Schedules, tracks runs, stores journals. Internal only, 2 replicas.
- `runner-wasm`  
  *Workhorse with sidecar.* A single pod runs **two containers**:
  - **runner** (pulls tasks, executes built-ins, sticky execution across steps)
  - **wasm-sidecar** (executes user actions via Unix socket; pre-compiled module cache)
- `connectors-*` (optional)  
  Webhook listeners for external systems (Slack, Stripe, etc.).
- `otel-collector`  
  Local telemetry sink.

**Stateful**
- `nats` (JetStream) as a StatefulSet (or use managed NATS/Kafka). SSD PVs, 3 replicas.

**Managed deps (outside cluster)**
- **Postgres** (Cloud SQL/RDS) — transactional store & RLS
- **Object storage** (S3/GCS/Azure) — buckets from IR

**Why the sidecar pattern**
- **Latency:** runner ↔ WASM over Unix socket is ~0.5–1 ms per call.
- **Safety:** hard caps on untrusted code without risking the runner process.
- **Scale:** scale pods by **pending work**, cap per-pod concurrency to avoid OOM.

**Autoscaling**
- `api-gateway`: HPA (CPU 60% target; min 2, max 20)
- `runner-wasm`: KEDA on **queue lag** (min 1, max 50)
- `kernel`: fixed 2 (usually fine)

**Security defaults**
- NetworkPolicies: default-deny egress; allow only DB, storage, IdP, NATS; WASM sidecar egress **off** by default.
- ServiceAccounts with least-privilege RBAC.
- Pod security: `runAsNonRoot`, `readOnlyRootFilesystem`, drop caps, `seccomp: RuntimeDefault`.
- ExternalSecrets for all creds (DB, S3, IdP, webhooks).

---

## 7) Networking & latency budgets

**Single region, same AZ (hot path)**  
- LB/TLS: 5–15 ms  
- API ↔ DB (1 round trip): 2–5 ms  
- API ↔ kernel: <1 ms  
- Runner ↔ WASM sidecar: ~0.5–1 ms  
- Queue publish/consume (idle NATS): 3–15 ms

**Guidelines**
- **Fast path synchronous**: ≤2 DB calls, no queue, no WASM if avoidable. Target p95 100–250 ms.
- **Background path**: queue + runner + WASM; return `202 Accepted`.  
- Keep **api/kernel/DB** in **same AZ**; multi-AZ later if needed.

---

## 8) Local development setups

### A) Solo mode (fastest)
```
mantiq init
mantiq plan
mantiq apply --local
mantiq up          # all-in-one process: SQLite + disk + embedded queue
```

### B) Docker Compose (team default)
`compose/docker-compose.yml` (trimmed):
```yaml
version: "3.9"
services:
  api:
    image: ghcr.io/yourorg/mantiq-api:dev
    ports: ["4580:8080"]
    env_file: [.env.dev]
    depends_on: [kernel,nats,minio,db]
    volumes: ["./mantiq.json:/app/mantiq.json:ro"]

  kernel:
    image: ghcr.io/yourorg/mantiq-kernel:dev
    env_file: [.env.dev]
    depends_on: [nats,db]

  runner:
    image: ghcr.io/yourorg/mantiq-runner-dev:latest
    env_file: [.env.dev]
    depends_on: [nats,db,minio]
    volumes:
      - ./.mantiq/cache:/work/cache
      - ./.mantiq/tmp:/work/tmp
    command: >
      sh -lc "wasm-sidecar --listen=unix:///work/wasm.sock --cache=/work/cache &
              mantiq-runner --wasm=unix:///work/wasm.sock --concurrency=4"

  nats:
    image: nats:2.10-alpine
    command: ["-js","-sd","/data/jetstream"]
    volumes: ["nats:/data"]
    ports: ["4222:4222","8222:8222"]

  minio:
    image: minio/minio
    command: server /data --console-address ":9001"
    environment: { MINIO_ROOT_USER: minio, MINIO_ROOT_PASSWORD: minio123 }
    volumes: ["minio:/data"]
    ports: ["9000:9000","9001:9001"]

  db:
    image: postgres:16-alpine
    environment:
      POSTGRES_DB: mantiq
      POSTGRES_USER: mantiq
      POSTGRES_PASSWORD: mantiq
    volumes: ["pg:/var/lib/postgresql/data"]

volumes: { pg: {}, nats: {}, minio: {} }
```

`.env.dev`:
```
DATABASE_URL=postgres://mantiq:mantiq@db:5432/mantiq
S3_ENDPOINT=http://minio:9000
S3_ACCESS_KEY=minio
S3_SECRET_KEY=minio123
NATS_URL=nats://nats:4222
```

Run:
```
docker compose -f compose/docker-compose.yml up -d
mantiq apply --endpoint http://localhost:4580 --env dev
```

### C) Local K8s (k3d/kind) — true sidecar pods  
Use the Helm chart in `/charts/mantiq-data` with `values.local.yaml` to deploy `runner-wasm` as a two-container pod.

---

## 9) Cloud deployment (Kubernetes “golden path”)

- **Namespaces:** `mantiq-control`, `mantiq-data-<env>`
- **Charts:** `/charts/mantiq-control` and `/charts/mantiq-data`
- **Managed deps:** Postgres (RDS/Cloud SQL), S3/GCS, optionally managed NATS/Kafka
- **Ingress:** public for `api-gateway` (and `control-api` if you expose it)

**Data plane values (essentials):**
```yaml
api:
  replicas: 2
  hpa: { min: 2, max: 20, cpu: 60 }

kernel:
  replicas: 2

runnerWasm:
  replicas: 1
  concurrencyPerPod: 4
  keda:
    min: 1
    max: 50
    trigger: { type: nats-jetstream, stream: workflow, consumer: runner, lagThreshold: 100 }

nats:
  enabled: false  # set true if self-hosting
  persistence:
    size: 50Gi
    storageClass: fast-ssd
```

**Security defaults in chart:**
- NetworkPolicies (default-deny egress; allow-lists)
- PodSecurityContext (non-root, read-only FS)
- ExternalSecrets templates for DB/S3/IdP/webhooks

---

## 10) The key pod: runner with WASM sidecar

Why this shape?  
- **Zero network hop** between runner and WASM (Unix socket) → ~0.5–1 ms overhead per call.  
- **Shared scratch** (`emptyDir`) for temp files, streams.  
- **Independent limits**: cap WASM memory/CPU tightly without throttling the runner.

### Minimal Deployment (runner + wasm sidecar)
```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: runner-wasm
  namespace: mantiq-data-prod
spec:
  replicas: 1
  selector: { matchLabels: { app: runner-wasm } }
  template:
    metadata: { labels: { app: runner-wasm } }
    spec:
      serviceAccountName: runner
      nodeSelector: { pool: worker }
      topologySpreadConstraints:
      - maxSkew: 1
        topologyKey: kubernetes.io/hostname
        whenUnsatisfiable: ScheduleAnyway
        labelSelector: { matchLabels: { app: runner-wasm } }
      containers:
      - name: runner
        image: ghcr.io/yourorg/mantiq-runner@sha256:...
        args: ["--queue=nats://nats:4222","--concurrency=4","--wasm=unix:///sockets/wasm.sock"]
        envFrom: [{ secretRef: { name: runner-env } }]
        volumeMounts:
        - { name: scratch, mountPath: /work }
        - { name: wasm-sock, mountPath: /sockets }
        resources:
          requests: { cpu: "500m", memory: "512Mi" }
          limits:   { cpu: "2",    memory: "1Gi" }
        readinessProbe: { httpGet: { path: /healthz, port: 8081 }, initialDelaySeconds: 5 }
        securityContext:
          runAsNonRoot: true
          readOnlyRootFilesystem: true
          allowPrivilegeEscalation: false
      - name: wasm
        image: ghcr.io/yourorg/mantiq-wasm-sidecar@sha256:...
        args: ["--listen=unix:///sockets/wasm.sock","--cache=/work/.wasm-cache","--max-concurrency=4"]
        envFrom: [{ secretRef: { name: wasm-env } }]
        volumeMounts:
        - { name: scratch, mountPath: /work }
        - { name: wasm-sock, mountPath: /sockets }
        resources:
          requests: { cpu: "500m", memory: "512Mi" }
          limits:   { cpu: "3",    memory: "2Gi" }
        securityContext:
          runAsNonRoot: true
          readOnlyRootFilesystem: true
          allowPrivilegeEscalation: false
      volumes:
      - name: scratch
        emptyDir: { sizeLimit: "4Gi" }
      - name: wasm-sock
        emptyDir: {}
```

---

## 11) WASM execution model

- Runtime: **Wasmtime** (WASI; WIT component model for typed host calls)
- Host capabilities (least privilege):
  - `db.query/select/update` (enforced by service identity & RLS)
  - `http.fetch` (egress allow-list)
  - `fs.temp` (shared `emptyDir` scratch)
  - `secrets.get("NAME")`
  - `time.now/sleep`, `queue.publish`
- Packaging: WASM modules as **OCI artifacts**, pinned by **digest**; signed (cosign) with SBOM.
- Sidecar keeps:
  - **Pre-compiled module cache** (fast cold starts)
  - **Per-pod concurrency** limits (e.g., 2–4)
  - **No default egress**; enable per action via IR

---

## 12) Migrations & “apply” flow

1. `mantiq plan` (locally/CI) compiles IR → plan:
   - DB migrations (SQL up/down)
   - Bucket diffs & lifecycle policies
   - Workflow graph changes (versioned)
   - Policy/RLS changes
2. Review plan in PR checks.
3. `mantiq apply` in CI:
   - Spawns **planner Job** in `mantiq-control`
   - Runs DB migrations transactionally
   - Applies storage changes
   - Publishes workflow versions to `kernel`
   - Rolls Deployments by **digest**

**Reproducibility:** All images & WASM modules referenced by **digest**, not tags.

---

## 13) Observability & SLOs

**Emit (OTel):**
- Traces: `workflow_id`, `run_id`, `step_id`, `attempt`
- Metrics: API latency/p95, queue lag, WASM cold-start count, runner concurrency, DB pool saturation
- Logs: structured JSON with correlation IDs

**Starter SLOs:**
- Read endpoints: **p95 < 200 ms**
- Write (ack only): **p95 < 350 ms**
- Workflow start (no backlog): **p95 < 200 ms**
- Error rate per route: **< 1%**

---

## 14) Performance guidance (quick)

- **Fast path vs background**: keep user-visible work synchronous if it’s <50–100 ms compute & ≤2 DB calls.
- **Sticky execution**: runner holds a run for multiple steps; yield only on waits/heavy/untrusted.
- **Step fusion**: merge micro-steps (<10 ms) to avoid orchestration overhead.
- **Placement**: keep API/kernel/DB in **same AZ**; object storage same region.
- **Warm pools**: min replicas: API 2, runner 1, wasm 1; pre-compile modules; cache by digest.
- **DB hygiene**: prepared statements, must-have indexes, avoid chatty sequences.

---

## 15) Security checklists

- [ ] ExternalSecrets for all creds (no raw secrets in manifests)
- [ ] NetworkPolicies default-deny; explicit egress allow-lists
- [ ] WASM sidecar egress off by default
- [ ] Non-root, read-only root FS; drop caps; seccomp default
- [ ] Image & WASM **signing** (cosign) and **digest pins**
- [ ] RLS generated from IR; unit tests for critical policies

---

## 16) Multi-tenancy options

1. **Namespace per tenant + RLS** (shared DB): simplest, cost-efficient.  
2. **Isolated DB/buckets per tenant**: higher isolation; toggle via IR adapters.  
3. Hybrid: control plane shared; data planes mapped to per-tenant resources.

---

## 17) Makefile targets (examples)

```makefile
plan:            ## compile IR and show plan
\tmantiq plan

apply-local:     ## apply plan to local adapters
\tmantiq apply --local

dev-up:          ## run dev stack (compose)
\tdocker compose -f compose/docker-compose.yml up -d

dev-down:
\tdocker compose -f compose/docker-compose.yml down -v

k8s-install:     ## install data plane to cluster using Helm
\thelm upgrade --install mantiq-data ./charts/mantiq-data -n mantiq-data -f charts/values.prod.yaml
```

---

## 18) FAQ (fast answers)

- **Why sidecar instead of a remote WASM pool?**  
  To keep per-action overhead ~sub-ms and avoid network/cold-start tax on every call.

- **Do we need Kubernetes from day 1?**  
  No. **Docker Compose** is perfect for local and single-VM prod. Move to K8s when you need autoscaling, isolation, and KEDA.

- **Isn’t a queue slow for user paths?**  
  With an idle in-cluster broker and warm workers, enqueue→delivery adds ~3–15 ms (NATS). Still, keep the user path **synchronous** when possible.

- **What about global users?**  
  Cache reads at the edge (CDN). Keep writes in one region to avoid consistency tax. Add regional read replicas later.

---

### Appendix A — Minimal K8s runner+sidecar (template)

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: runner-wasm
  namespace: mantiq-data-prod
spec:
  replicas: 1
  selector: { matchLabels: { app: runner-wasm } }
  template:
    metadata: { labels: { app: runner-wasm } }
    spec:
      serviceAccountName: runner
      nodeSelector: { pool: worker }
      containers:
      - name: runner
        image: ghcr.io/yourorg/mantiq-runner@sha256:...
        args: ["--queue=nats://nats:4222","--concurrency=4","--wasm=unix:///sockets/wasm.sock"]
        envFrom: [{ secretRef: { name: runner-env } }]
        volumeMounts:
        - { name: work, mountPath: /work }
        - { name: sockets, mountPath: /sockets }
        securityContext: { runAsNonRoot: true, readOnlyRootFilesystem: true, allowPrivilegeEscalation: false }
        resources: { requests: { cpu: "500m", memory: "512Mi" }, limits: { cpu: "2", memory: "1Gi" } }
      - name: wasm-sidecar
        image: ghcr.io/yourorg/mantiq-wasm-sidecar@sha256:...
        args: ["--listen=unix:///sockets/wasm.sock","--cache=/work/.wasm-cache","--max-concurrency=4"]
        envFrom: [{ secretRef: { name: wasm-env } }]
        volumeMounts:
        - { name: work, mountPath: /work }
        - { name: sockets, mountPath: /sockets }
        securityContext: { runAsNonRoot: true, readOnlyRootFilesystem: true, allowPrivilegeEscalation: false }
        resources: { requests: { cpu: "500m", memory: "512Mi" }, limits: { cpu: "3", memory: "2Gi" } }
      volumes:
      - name: work
        emptyDir: { sizeLimit: "4Gi" }
      - name: sockets
        emptyDir: {}
```

---

### Appendix B — Minimal docker-compose for dev (template)

See **Section 8B**. Duplicate `compose/docker-compose.yml` and `.env.dev`, then:

```
docker compose -f compose/docker-compose.yml up -d
```
