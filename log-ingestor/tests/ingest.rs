use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use log_ingestor::ingest;
use tower::ServiceExt;

#[tokio::test]
async fn accepts_valid_payload() {
    let (sender, _receiver) = tokio::sync::mpsc::channel(1000);
    let app = ingest::router(sender);

    let request = Request::builder()
        .method("POST")
        .uri("/ingest")
        .header("content-type", "application/json")
        .body(Body::from(
            r#"{"level":"info","service":"api","message":"ok"}"#,
        ))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::ACCEPTED);
}
