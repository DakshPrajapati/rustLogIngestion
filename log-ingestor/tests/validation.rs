use log_ingestor::models::IngestRequest;

#[test]
fn rejects_missing_required_fields() {
    let json = r#"{"message":"hi"}"#;
    let req: Result<IngestRequest, _> = serde_json::from_str(json);
    assert!(req.is_ok());
    assert!(req.unwrap().validate().is_err());
}

#[test]
fn accepts_minimal_valid_payload() {
    let json = r#"{"level":"info","service":"api","message":"ok"}"#;
    let req: IngestRequest = serde_json::from_str(json).unwrap();
    assert!(req.validate().is_ok());
}
