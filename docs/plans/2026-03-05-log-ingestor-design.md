# Log Ingestor (SQLite) Design

## Overview
Build a single-binary Rust service that ingests JSON log events over HTTP, buffers them in memory, and persists them to SQLite in batches. Provide a minimal query endpoint to fetch recent logs with filters. Target throughput is 5-10k events/sec on a laptop.

## Goals
- Reliable ingestion with backpressure under load.
- Simple, resume-ready architecture with clear tradeoffs.
- SQLite-backed persistence with indexed queries.

## Non-Goals
- Multi-node scaling or distributed consensus.
- Full-text search or advanced analytics.
- End-to-end log shipping pipeline.

## Architecture
- Single async HTTP server for ingest and query.
- Bounded in-memory queue decouples request handling from storage.
- Single writer task flushes batches to SQLite in a transaction.

## Components
- Ingest handler: validates JSON, normalizes fields, assigns UUID and received timestamp, enqueues.
- Queue: bounded buffer; returns 429 when full.
- Writer: drains queue into batches by size or interval; writes via a single SQLite connection.
- Storage: SQLite schema and indices for time, service, level.
- Query handler: paged reads filtered by time range, level, service.

## Data Flow
1. Client sends JSON to POST /ingest.
2. Handler validates and normalizes; stamps received_at; enqueues.
3. Writer drains queue into batch (size N or interval T) and inserts within one transaction.
4. Handler responds 202 on enqueue success; 429 if queue full.
5. GET /logs reads from SQLite with filters and pagination.

## Schema
Table: logs
- id TEXT PRIMARY KEY
- received_at INTEGER (unix millis)
- timestamp INTEGER (optional source timestamp)
- level TEXT
- service TEXT
- message TEXT
- fields TEXT (JSON string for extra fields)

Indexes
- idx_logs_received_at
- idx_logs_service_received_at
- idx_logs_level_received_at

## Error Handling and Reliability
- Invalid JSON or missing required fields returns 400.
- Queue full returns 429 with Retry-After.
- SQLite busy or IO errors are logged and the batch is retried or dropped based on policy.
- Graceful shutdown drains the queue and flushes the final batch.

## Testing
- Unit tests for validation and normalization.
- Integration tests for ingest -> SQLite persistence and filtered queries.
- Load test hitting 5-10k EPS to capture throughput and latency.

## Configuration
- Queue size, batch size, flush interval, and SQLite file path are configurable via env vars or CLI flags.

## API Endpoints
- POST /ingest
- GET /logs?service=...&level=...&since=...&until=...&limit=...&cursor=...
