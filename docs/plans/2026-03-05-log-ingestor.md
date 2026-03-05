# Log Ingestor (SQLite) Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a single-binary Rust service that ingests JSON logs over HTTP, buffers them in memory, and persists them to SQLite in batches with a simple query endpoint.

**Architecture:** One async HTTP server for ingest and query. A bounded in-memory queue decouples ingestion from persistence. A single writer task flushes batched inserts into SQLite transactions.

**Tech Stack:** Rust, Tokio, Axum, Serde, SQLx (SQLite), UUID, Tracing

---

### Task 1: Initialize Rust project and dependencies

**Files:**
- Create: `log-ingestor/Cargo.toml`
- Create: `log-ingestor/src/main.rs`

**Step 1: Create the project**

Run: `cargo new log-ingestor`
Expected: new crate created under `log-ingestor`.

**Step 2: Add dependencies**

Edit `log-ingestor/Cargo.toml` to include:

```toml
[dependencies]
axum = "0.7"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
uuid = { version = "1", features = ["v4", "serde"] }
sqlx = { version = "0.7", features = ["runtime-tokio", "sqlite", "uuid", "chrono"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
thiserror = "1"
time = { version = "0.3", features = ["formatting", "serde"] }
```

**Step 3: Build to verify dependencies**

Run: `cargo build`
Expected: Build succeeds.

**Step 4: Commit**

```bash
git add log-ingestor/Cargo.toml log-ingestor/src/main.rs
git commit -m "chore: initialize log ingestor crate"
```

### Task 2: Define data models and validation

**Files:**
- Create: `log-ingestor/src/models.rs`
- Modify: `log-ingestor/src/main.rs`
- Create: `log-ingestor/src/error.rs`
- Create: `log-ingestor/tests/validation.rs`

**Step 1: Write the failing tests**

```rust
use log_ingestor::models::IngestRequest;

#[test]
fn rejects_missing_required_fields() {
    let json = r#"{"message":"hi"}"#;
    let req: Result<IngestRequest, _> = serde_json::from_str(json);
    assert!(req.is_ok());
    assert!(req.unwrap().validate().is_err());
}

#[test]
fn accepts_minimal_valid_payload() {
    let json = r#"{"level":"info","service":"api","message":"ok"}"#;
    let req: IngestRequest = serde_json::from_str(json).unwrap();
    assert!(req.validate().is_ok());
}
```

**Step 2: Run tests to verify they fail**

Run: `cargo test -p log-ingestor --test validation`
Expected: FAIL with missing types/functions.

**Step 3: Write minimal implementation**

```rust
// src/models.rs
use serde::Deserialize;

#[derive(Deserialize)]
pub struct IngestRequest {
    pub level: Option<String>,
    pub service: Option<String>,
    pub message: Option<String>,
    pub timestamp: Option<i64>,
    #[serde(default)]
    pub fields: serde_json::Value,
}

impl IngestRequest {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.level.as_deref().unwrap_or("").is_empty() {
            return Err("missing level");
        }
        if self.service.as_deref().unwrap_or("").is_empty() {
            return Err("missing service");
        }
        if self.message.as_deref().unwrap_or("").is_empty() {
            return Err("missing message");
        }
        Ok(())
    }
}
```

Expose `models` from `src/main.rs` (or `lib.rs` if created).

**Step 4: Run tests to verify they pass**

Run: `cargo test -p log-ingestor --test validation`
Expected: PASS.

**Step 5: Commit**

```bash
git add log-ingestor/src/models.rs log-ingestor/src/error.rs log-ingestor/tests/validation.rs log-ingestor/src/main.rs
git commit -m "feat: add ingest request validation"
```

### Task 3: Add SQLite schema and storage layer

**Files:**
- Create: `log-ingestor/migrations/001_create_logs.sql`
- Create: `log-ingestor/src/storage.rs`
- Create: `log-ingestor/tests/storage.rs`

**Step 1: Write the failing test**

```rust
use log_ingestor::storage::{init_db, insert_batch, LogRecord};

#[tokio::test]
async fn inserts_and_reads_logs() {
    let db = init_db(":memory:").await.unwrap();
    let record = LogRecord::test_fixture();
    insert_batch(&db, &[record]).await.unwrap();
    let rows = db.fetch_all("SELECT id FROM logs").await.unwrap();
    assert_eq!(rows.len(), 1);
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -p log-ingestor --test storage`
Expected: FAIL with missing types/functions.

**Step 3: Write minimal implementation**

```sql
-- migrations/001_create_logs.sql
CREATE TABLE IF NOT EXISTS logs (
  id TEXT PRIMARY KEY,
  received_at INTEGER NOT NULL,
  timestamp INTEGER,
  level TEXT NOT NULL,
  service TEXT NOT NULL,
  message TEXT NOT NULL,
  fields TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_logs_received_at ON logs(received_at);
CREATE INDEX IF NOT EXISTS idx_logs_service_received_at ON logs(service, received_at);
CREATE INDEX IF NOT EXISTS idx_logs_level_received_at ON logs(level, received_at);
```

Implement `init_db` to open SQLite, apply the migration, and return a handle. Implement `insert_batch` using a transaction.

**Step 4: Run tests to verify they pass**

Run: `cargo test -p log-ingestor --test storage`
Expected: PASS.

**Step 5: Commit**

```bash
git add log-ingestor/migrations/001_create_logs.sql log-ingestor/src/storage.rs log-ingestor/tests/storage.rs
git commit -m "feat: add sqlite schema and storage"
```

### Task 4: Implement ingest handler and queue

**Files:**
- Create: `log-ingestor/src/ingest.rs`
- Modify: `log-ingestor/src/main.rs`
- Create: `log-ingestor/tests/ingest.rs`

**Step 1: Write the failing test**

```rust
#[tokio::test]
async fn returns_202_on_enqueue() {
    // spin up app, post valid JSON, expect 202
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -p log-ingestor --test ingest`
Expected: FAIL with missing routes.

**Step 3: Write minimal implementation**

Implement a POST `/ingest` route in Axum that:
- Parses JSON into `IngestRequest`
- Validates required fields
- Enqueues into a bounded `tokio::sync::mpsc` channel
- Returns 202 on success, 400 on validation error, 429 if queue is full

**Step 4: Run tests to verify they pass**

Run: `cargo test -p log-ingestor --test ingest`
Expected: PASS.

**Step 5: Commit**

```bash
git add log-ingestor/src/ingest.rs log-ingestor/src/main.rs log-ingestor/tests/ingest.rs
git commit -m "feat: add ingest endpoint and queue"
```

### Task 5: Implement writer task (batching + SQLite insert)

**Files:**
- Create: `log-ingestor/src/writer.rs`
- Modify: `log-ingestor/src/main.rs`
- Create: `log-ingestor/tests/writer.rs`

**Step 1: Write the failing test**

```rust
#[tokio::test]
async fn writer_flushes_batches() {
    // enqueue records, run writer, verify sqlite has rows
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -p log-ingestor --test writer`
Expected: FAIL.

**Step 3: Write minimal implementation**

Implement a background task that:
- Drains the channel into a Vec
- Flushes when size N reached or after interval T
- Inserts via a single SQLite transaction

**Step 4: Run tests to verify they pass**

Run: `cargo test -p log-ingestor --test writer`
Expected: PASS.

**Step 5: Commit**

```bash
git add log-ingestor/src/writer.rs log-ingestor/src/main.rs log-ingestor/tests/writer.rs
git commit -m "feat: add batch writer task"
```

### Task 6: Implement query endpoint

**Files:**
- Create: `log-ingestor/src/query.rs`
- Modify: `log-ingestor/src/main.rs`
- Create: `log-ingestor/tests/query.rs`

**Step 1: Write the failing test**

```rust
#[tokio::test]
async fn queries_logs_with_filters() {
    // seed sqlite with logs, query by service/level/time
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -p log-ingestor --test query`
Expected: FAIL.

**Step 3: Write minimal implementation**

Implement GET `/logs` with filters:
- `service`, `level`, `since`, `until`, `limit`, `cursor`
- Query SQLite with indices and return JSON array

**Step 4: Run tests to verify they pass**

Run: `cargo test -p log-ingestor --test query`
Expected: PASS.

**Step 5: Commit**

```bash
git add log-ingestor/src/query.rs log-ingestor/src/main.rs log-ingestor/tests/query.rs
git commit -m "feat: add query endpoint"
```

### Task 7: Wire config + graceful shutdown

**Files:**
- Create: `log-ingestor/src/config.rs`
- Modify: `log-ingestor/src/main.rs`

**Step 1: Write the failing test**

```rust
#[test]
fn loads_defaults_from_env() {
    // set env vars, load config, assert values
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -p log-ingestor --test config`
Expected: FAIL.

**Step 3: Write minimal implementation**

Implement config for:
- queue size
- batch size
- flush interval
- sqlite path

Add shutdown handling to drain queue and flush final batch.

**Step 4: Run tests to verify they pass**

Run: `cargo test -p log-ingestor --test config`
Expected: PASS.

**Step 5: Commit**

```bash
git add log-ingestor/src/config.rs log-ingestor/src/main.rs log-ingestor/tests/config.rs
git commit -m "feat: add config and graceful shutdown"
```

### Task 8: Add README and basic run instructions

**Files:**
- Create: `log-ingestor/README.md`

**Step 1: Write README**

Include:
- Project overview
- Running the server
- Example curl for ingest
- Example curl for query

**Step 2: Commit**

```bash
git add log-ingestor/README.md
git commit -m "docs: add log ingestor readme"
```

---

Plan complete and saved to `docs/plans/2026-03-05-log-ingestor.md`. Two execution options:

1. Subagent-Driven (this session) - I dispatch fresh subagent per task, review between tasks, fast iteration
2. Parallel Session (separate) - Open new session with executing-plans, batch execution with checkpoints

Which approach?
