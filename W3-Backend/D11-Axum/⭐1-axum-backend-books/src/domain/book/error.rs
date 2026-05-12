use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct BookApiError {
    pub error: String,
}
