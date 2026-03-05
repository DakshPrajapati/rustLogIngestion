use std::env;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Config {
    pub queue_size: usize,
    pub batch_size: usize,
    pub flush_interval: Duration,
    pub sqlite_path: String,
}

impl Config {
    pub fn from_env() -> Self {
        let queue_size = read_usize("LOG_INGESTOR_QUEUE_SIZE", 1000);
        let batch_size = read_usize("LOG_INGESTOR_BATCH_SIZE", 1000);
        let flush_interval_ms = read_u64("LOG_INGESTOR_FLUSH_INTERVAL_MS", 500);
        let sqlite_path = read_string("LOG_INGESTOR_SQLITE_PATH", "log-ingestor.db");

        Self {
            queue_size,
            batch_size,
            flush_interval: Duration::from_millis(flush_interval_ms),
            sqlite_path,
        }
    }
}

fn read_string(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

fn read_usize(key: &str, default: usize) -> usize {
    env::var(key)
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(default)
}

fn read_u64(key: &str, default: u64) -> u64 {
    env::var(key)
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(default)
}
