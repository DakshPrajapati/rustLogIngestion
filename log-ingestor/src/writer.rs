use std::time::Duration;

use tokio::sync::mpsc;
use tokio::time;
use tracing::error;

use crate::models::IngestRequest;
use crate::storage::{self, LogRecord};

fn record_from_request(request: IngestRequest) -> LogRecord {
    LogRecord {
        id: uuid::Uuid::new_v4(),
        received_at: ::time::OffsetDateTime::now_utc().unix_timestamp(),
        timestamp: request.timestamp,
        level: request.level.unwrap_or_default(),
        service: request.service.unwrap_or_default(),
        message: request.message.unwrap_or_default(),
        fields: request.fields,
    }
}

pub async fn run_writer(
    mut receiver: mpsc::Receiver<IngestRequest>,
    pool: sqlx::SqlitePool,
    batch_size: usize,
    flush_interval: Duration,
) -> Result<(), sqlx::Error> {
    let mut buffer: Vec<LogRecord> = Vec::with_capacity(batch_size.max(1));
    let mut ticker = time::interval(flush_interval);

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                if !buffer.is_empty() {
                    if let Err(err) = storage::insert_batch(&pool, &buffer).await {
                        error!(error = %err, "failed to insert log batch");
                    }
                    buffer.clear();
                }
            }
            maybe_request = receiver.recv() => {
                match maybe_request {
                    Some(request) => {
                        buffer.push(record_from_request(request));
                        if buffer.len() >= batch_size {
                            if let Err(err) = storage::insert_batch(&pool, &buffer).await {
                                error!(error = %err, "failed to insert log batch");
                            }
                            buffer.clear();
                        }
                    }
                    None => {
                        if !buffer.is_empty() {
                            if let Err(err) = storage::insert_batch(&pool, &buffer).await {
                                error!(error = %err, "failed to insert log batch");
                            }
                        }
                        return Ok(());
                    }
                }
            }
        }
    }
}
