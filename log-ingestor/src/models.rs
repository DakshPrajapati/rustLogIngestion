use serde::Deserialize;

#[derive(Deserialize)]
pub struct IngestRequest {
    pub level: Option<String>,
    pub service: Option<String>,
    pub message: Option<String>,
    pub timestamp: Option<i64>,
    #[serde(default)]
    pub fields: serde_json::Value,
}

impl IngestRequest {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.level.as_deref().unwrap_or("").is_empty() {
            return Err("missing level");
        }
        if self.service.as_deref().unwrap_or("").is_empty() {
            return Err("missing service");
        }
        if self.message.as_deref().unwrap_or("").is_empty() {
            return Err("missing message");
        }
        Ok(())
    }
}
