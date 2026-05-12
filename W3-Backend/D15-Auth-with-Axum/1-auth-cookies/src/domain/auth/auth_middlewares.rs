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
    // TODO: Read the session, build a CurrentUser (authenticated or not), inject into extensions, call next
    todo!()
}

pub async fn required_authentication(_req: Request, _next: Next) -> Response {
    // TODO: Check CurrentUser from extensions; reject with 401 if not authenticated, else call next and set Cache-Control: no-store
    todo!()
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// authenticate:
//   - Read the session from extensions, check for "authenticated_user_id", build CurrentUser accordingly
//   - Insert the CurrentUser back into extensions before calling next
//   - Look up: Request::extensions_mut, tower_sessions::Session::get, CurrentUser
//
// required_authentication:
//   - Get CurrentUser from extensions; if not authenticated, return 401 early
//   - After calling next, add Cache-Control: no-store to the response headers
//   - Look up: CACHE_CONTROL, HeaderMap::insert, Next::run
