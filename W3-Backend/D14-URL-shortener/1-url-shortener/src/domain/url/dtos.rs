use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Deserialize)]
pub struct CreateUrl {
    pub original_url: String,
}

#[derive(Debug, Serialize)]
pub struct CreateUrlResponse {
    pub short_code: String,
    pub short_url: String,
    pub original_url: String,
}

#[derive(Debug)]
pub struct CreateUrlRecord {
    pub short_code: String,
    pub original_url: String,
}

impl From<CreateUrlRecord> for CreateUrlResponse {
    fn from(record: CreateUrlRecord) -> Self {
        Self {
            short_url: format!("http://localhost:8000/{}", record.short_code),
            short_code: record.short_code,
            original_url: record.original_url,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct UrlStats {
    pub short_code: String,
    pub original_url: String,
    pub click_count: i32,
    pub created_at: OffsetDateTime,
}
