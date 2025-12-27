use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ActorApiError {
    pub error: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ActorError {
    #[error("Actor with id {0} not found")]
    NotFound(i32),
    #[error("Invalid birth year: {0}. Year must be between 1800 and 2100")]
    InvalidBirthYear(i16),
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl IntoResponse for ActorError {
    fn into_response(self) -> Response {
        let (status_code, error_message) = match self {
            ActorError::NotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            ActorError::InvalidBirthYear(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            ActorError::Database(ref err) => {
                tracing::error!("Database error: {err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".to_string(),
                )
            }
        };

        (status_code, Json(ActorApiError { error: error_message })).into_response()
    }
}
