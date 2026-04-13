use axum::Json;
use axum::body::Body;
use axum::http::{Response, StatusCode};
use axum::response::IntoResponse;
use serde::Serialize;
use sqlx::Error as SqlxError;
use thiserror::Error;

use crate::domain::error::data_error::DataError;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error")]
    Database(#[from] DataError),

    #[error("Failed loading session")]
    Session(#[from] tower_sessions::session::Error),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Database error: {0}")]
    Sqlx(#[from] SqlxError),
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub status: u16,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response<Body> {
        let (status, error_message) = match &self {
            AppError::Database(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            AppError::Session(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
            AppError::Sqlx(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        };

        tracing::error!("Error: {}", error_message);

        let error_response = ErrorResponse {
            error: error_message,
            status: status.as_u16(),
        };

        (status, Json(error_response)).into_response()
    }
}
