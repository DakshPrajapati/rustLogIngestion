# Log Ingestor

Log Ingestor is a small Axum-based service that accepts log events over HTTP,
stores them in SQLite, and exposes a query endpoint to retrieve them.

## Running the server

From the repo root:

```bash
cargo run --manifest-path log-ingestor/Cargo.toml
```

The server listens on `http://localhost:3000`.

Optional environment variables:

- `LOG_INGESTOR_SQLITE_PATH` (default: `log-ingestor.db`)
- `LOG_INGESTOR_QUEUE_SIZE` (default: `1000`)
- `LOG_INGESTOR_BATCH_SIZE` (default: `1000`)
- `LOG_INGESTOR_FLUSH_INTERVAL_MS` (default: `500`)

## Example curl for ingest

```bash
curl -X POST http://localhost:3000/ingest \
  -H 'Content-Type: application/json' \
  -d '{
    "level": "info",
    "service": "payments",
    "message": "charge complete",
    "timestamp": 1700000000,
    "fields": {"order_id": "ord_123"}
  }'
```

## Example curl for query

```bash
curl 'http://localhost:3000/logs?service=payments&level=info&limit=5'
```
