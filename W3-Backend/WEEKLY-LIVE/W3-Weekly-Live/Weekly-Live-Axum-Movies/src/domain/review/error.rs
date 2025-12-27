use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ReviewApiError {
    pub error: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ReviewError {
    #[error("Review with id {0} not found")]
    NotFound(i32),
    #[error("Invalid rating {0}: must be between 1 and 10")]
    InvalidRating(i16),
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl IntoResponse for ReviewError {
    fn into_response(self) -> Response {
        let (status_code, error_message) = match self {
            ReviewError::NotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            ReviewError::InvalidRating(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            ReviewError::Database(ref err) => {
                tracing::error!("Database error: {err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".to_string(),
                )
            }
        };

        (status_code, Json(ReviewApiError { error: error_message })).into_response()
    }
}
