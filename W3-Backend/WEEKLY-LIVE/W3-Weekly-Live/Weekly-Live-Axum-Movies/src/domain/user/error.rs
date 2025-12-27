use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct UserApiError {
    pub error: String,
}

#[derive(Debug, thiserror::Error)]
pub enum UserError {
    #[error("User with id {0} not found")]
    NotFound(i32),
    #[error("Username '{0}' is already taken")]
    DuplicateUsername(String),
    #[error("Email '{0}' is already registered")]
    DuplicateEmail(String),
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl IntoResponse for UserError {
    fn into_response(self) -> Response {
        let (status_code, error_message) = match self {
            UserError::NotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            UserError::DuplicateUsername(_) => (StatusCode::CONFLICT, self.to_string()),
            UserError::DuplicateEmail(_) => (StatusCode::CONFLICT, self.to_string()),
            UserError::Database(ref err) => {
                tracing::error!("Database error: {err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".to_string(),
                )
            }
        };

        (status_code, Json(UserApiError { error: error_message })).into_response()
    }
}
