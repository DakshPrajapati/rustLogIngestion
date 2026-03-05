use log_ingestor::storage::{init_db, insert_batch, LogRecord};

#[tokio::test]
async fn inserts_and_reads_logs() {
    let db = init_db(":memory:").await.unwrap();
    let record = LogRecord::test_fixture();
    insert_batch(&db, &[record]).await.unwrap();
    let rows = sqlx::query("SELECT id FROM logs")
        .fetch_all(&db)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
}
