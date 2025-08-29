use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CACHE_CONTROL;
use axum::middleware::Next;
use axum::response::{IntoResponse, Json, Response};
use tower_sessions::Session;

use crate::common::api_response::ApiResponse;
use crate::domain::auth::dto::AuthData;
use crate::domain::error::app_error::AppError;
use crate::domain::user::current_user::CurrentUser;

pub async fn authenticate(_req: Request, _next: Next) -> Result<Response, AppError> {
    // TODO: Get Session from request extensions
    // TODO: If no session, create unauthenticated CurrentUser and proceed
    // TODO: Get "authenticated_user_id" from session
    // TODO: Create CurrentUser with is_authenticated and user_id based on session data
    // TODO: Insert CurrentUser into request extensions
    // TODO: Call next.run(req) and return response
    todo!()
}

pub async fn required_authentication(_req: Request, _next: Next) -> Response {
    // TODO: Get CurrentUser from request extensions (or use default)
    // TODO: If not authenticated, return UNAUTHORIZED with error message
    // TODO: Call next.run(req) to proceed
    // TODO: Add "no-store" Cache-Control header to response
    // TODO: Return the response
    todo!()
}
