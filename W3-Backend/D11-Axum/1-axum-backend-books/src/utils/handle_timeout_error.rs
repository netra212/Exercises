use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use std::error::Error;

pub async fn handle_timeout_error(err: Box<dyn Error + Send + Sync>) -> Response {
    (
        StatusCode::REQUEST_TIMEOUT,
        format!("Request took too long: {err}"),
    )
        .into_response()
}
