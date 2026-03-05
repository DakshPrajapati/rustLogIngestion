use std::time::Duration;

use log_ingestor::{models::IngestRequest, storage, writer};
use sqlx::Row;

#[tokio::test]
async fn writer_flushes_batches() {
    let pool = storage::init_db(":memory:").await.unwrap();
    let (sender, receiver) = tokio::sync::mpsc::channel(1000);

    let writer_task = tokio::spawn(writer::run_writer(
        receiver,
        pool.clone(),
        2,
        Duration::from_millis(50),
    ));

    for _ in 0..3 {
        sender
            .send(IngestRequest {
                level: Some("info".to_string()),
                service: Some("api".to_string()),
                message: Some("ok".to_string()),
                timestamp: None,
                fields: serde_json::json!({}),
            })
            .await
            .unwrap();
    }

    drop(sender);
    writer_task.await.unwrap().unwrap();

    let rows = sqlx::query("SELECT id FROM logs")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(rows.len(), 3);
}
