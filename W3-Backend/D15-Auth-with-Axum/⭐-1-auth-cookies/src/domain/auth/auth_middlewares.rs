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

pub async fn authenticate(req: Request, next: Next) -> Result<Response, AppError> {
    let session = match req.extensions().get::<Session>() {
        Some(session) => session,
        None => {
            // No session available, proceed with unauthenticated user
            let current_user = CurrentUser {
                is_authenticated: false,
                user_id: None,
            };

            let mut req = req;
            req.extensions_mut().insert(current_user);
            return Ok(next.run(req).await);
        }
    };

    let user_id = session.get::<i32>("authenticated_user_id").await?;

    let mut current_user = CurrentUser {
        is_authenticated: false,
        user_id: None,
    };

    if let Some(id) = user_id {
        current_user.is_authenticated = true;
        current_user.user_id = Some(id);
    }

    let mut req = req;
    req.extensions_mut().insert(current_user);

    Ok(next.run(req).await)
}

pub async fn required_authentication(req: Request, next: Next) -> Response {
    let current_user = req.extensions().get::<CurrentUser>().cloned().unwrap_or_default();

    if !current_user.is_authenticated {
        let response = ApiResponse::<AuthData> {
            success: false,
            data: None,
            error: Some("Authentication required".to_string()),
        };

        return (StatusCode::UNAUTHORIZED, Json(response)).into_response();
    }

    let mut res = next.run(req).await;

    res.headers_mut()
        .insert(CACHE_CONTROL, "no-store".parse().unwrap());

    res
}
