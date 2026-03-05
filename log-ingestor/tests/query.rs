use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use log_ingestor::{query, storage};
use log_ingestor::storage::{insert_batch, LogRecord};
use tower::ServiceExt;
use uuid::Uuid;

#[tokio::test]
async fn queries_logs_with_filters() {
    let pool = storage::init_db(":memory:").await.unwrap();
    let app = query::router(pool.clone());

    let records = vec![
        LogRecord {
            id: Uuid::new_v4(),
            received_at: 1000,
            timestamp: Some(900),
            level: "info".to_string(),
            service: "api".to_string(),
            message: "ok".to_string(),
            fields: serde_json::json!({"a": 1}),
        },
        LogRecord {
            id: Uuid::new_v4(),
            received_at: 1100,
            timestamp: Some(1000),
            level: "warn".to_string(),
            service: "api".to_string(),
            message: "warn".to_string(),
            fields: serde_json::json!({}),
        },
        LogRecord {
            id: Uuid::new_v4(),
            received_at: 1200,
            timestamp: Some(1100),
            level: "info".to_string(),
            service: "web".to_string(),
            message: "other".to_string(),
            fields: serde_json::json!({}),
        },
    ];
    insert_batch(&pool, &records).await.unwrap();

    let request = Request::builder()
        .method("GET")
        .uri("/logs?service=api&level=info&since=900&until=1150&limit=10")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let entries: Vec<serde_json::Value> = serde_json::from_slice(&body).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["service"].as_str().unwrap(), "api");
    assert_eq!(entries[0]["level"].as_str().unwrap(), "info");

    let request = Request::builder()
        .method("GET")
        .uri("/logs?limit=2")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let entries: Vec<serde_json::Value> = serde_json::from_slice(&body).unwrap();
    assert_eq!(entries.len(), 2);
    let first = entries[0]["received_at"].as_i64().unwrap();
    let second = entries[1]["received_at"].as_i64().unwrap();
    assert!(first > second);
}
