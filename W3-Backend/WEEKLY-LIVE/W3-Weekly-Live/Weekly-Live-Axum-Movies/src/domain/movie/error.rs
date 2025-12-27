use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct MovieApiError {
    pub error: String,
}

#[derive(Debug, thiserror::Error)]
pub enum MovieError {
    #[error("Movie with id {0} not found")]
    NotFound(i32),
    #[error("Actor with id {0} not found")]
    ActorNotFound(i32),
    #[error("Genre with id {0} not found")]
    GenreNotFound(i32),
    #[error("Invalid release year: {0}. Year must be between 1800 and 2100")]
    InvalidReleaseYear(i16),
    #[error("Actor {actor_id} is not in movie {movie_id}")]
    ActorNotInMovie { movie_id: i32, actor_id: i32 },
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl IntoResponse for MovieError {
    fn into_response(self) -> Response {
        let (status_code, error_message) = match self {
            MovieError::NotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            MovieError::ActorNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            MovieError::GenreNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            MovieError::InvalidReleaseYear(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            MovieError::ActorNotInMovie { .. } => (StatusCode::NOT_FOUND, self.to_string()),
            MovieError::Database(ref err) => {
                tracing::error!("Database error: {err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".to_string(),
                )
            }
        };

        (status_code, Json(MovieApiError { error: error_message })).into_response()
    }
}
