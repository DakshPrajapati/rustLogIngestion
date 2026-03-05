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
