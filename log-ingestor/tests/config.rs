use std::time::Duration;

use log_ingestor::config::Config;

#[test]
fn loads_defaults_from_env() {
    std::env::remove_var("LOG_INGESTOR_QUEUE_SIZE");
    std::env::remove_var("LOG_INGESTOR_BATCH_SIZE");
    std::env::remove_var("LOG_INGESTOR_FLUSH_INTERVAL_MS");
    std::env::remove_var("LOG_INGESTOR_SQLITE_PATH");

    let config = Config::from_env();

    assert_eq!(config.queue_size, 1000);
    assert_eq!(config.batch_size, 1000);
    assert_eq!(config.flush_interval, Duration::from_millis(500));
    assert_eq!(config.sqlite_path, "log-ingestor.db");
}

#[test]
fn loads_overrides_from_env() {
    std::env::set_var("LOG_INGESTOR_QUEUE_SIZE", "42");
    std::env::set_var("LOG_INGESTOR_BATCH_SIZE", "7");
    std::env::set_var("LOG_INGESTOR_FLUSH_INTERVAL_MS", "250");
    std::env::set_var("LOG_INGESTOR_SQLITE_PATH", "tmp/test.db");

    let config = Config::from_env();

    assert_eq!(config.queue_size, 42);
    assert_eq!(config.batch_size, 7);
    assert_eq!(config.flush_interval, Duration::from_millis(250));
    assert_eq!(config.sqlite_path, "tmp/test.db");

    std::env::remove_var("LOG_INGESTOR_QUEUE_SIZE");
    std::env::remove_var("LOG_INGESTOR_BATCH_SIZE");
    std::env::remove_var("LOG_INGESTOR_FLUSH_INTERVAL_MS");
    std::env::remove_var("LOG_INGESTOR_SQLITE_PATH");
}
