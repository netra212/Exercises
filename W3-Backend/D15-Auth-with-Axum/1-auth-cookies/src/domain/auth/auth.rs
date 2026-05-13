use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use tower_sessions::Session;
use validator::Validate;

use crate::app_state::AppState;
use crate::domain::auth::dto::{AuthFieldErrors, AuthFormDto, AuthResponse};
use crate::domain::error::app_error::AppError;
use crate::domain::error::data_error::DataError;
use crate::domain::user::current_user::CurrentUser;
use crate::domain::user::user_db::User;

pub struct Auth;

impl Auth {
    pub async fn signup(
        Extension(_current_user): Extension<CurrentUser>,
        State(_app_state): State<AppState>,
        Json(_user_form): Json<AuthFormDto>,
    ) -> Result<Response, AppError> {
        // TODO: Validate the form, create the user, return 201 or error (duplicate email → 400)
        todo!()
    }

    pub async fn login_form(Extension(current_user): Extension<CurrentUser>) -> Response {
        (
            StatusCode::OK,
            Json(AuthResponse {
                is_authenticated: current_user.is_authenticated,
                success: true,
                errors: None,
            }),
        )
            .into_response()
    }

    pub async fn login(
        Extension(_current_user): Extension<CurrentUser>,
        State(_app_state): State<AppState>,
        Extension(_session): Extension<Session>,
        Json(_user_form): Json<AuthFormDto>,
    ) -> Result<Response, AppError> {
        // TODO: Validate the form, authenticate the user, store user_id in session, return 200 or 401
        todo!()
    }

    pub async fn logout(
        Extension(_session): Extension<Session>,
    ) -> Result<Response, AppError> {
        // TODO: Delete the session and return 200 with is_authenticated: false
        todo!()
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// signup:
//   - user_form.validate().map_err(|e| /* return BAD_REQUEST with AuthFieldErrors */)?
//   - match User::create(&app_state.pool, &user_form.email, &user_form.password).await { ... }
//   - Ok(()) → (StatusCode::CREATED, Json(AuthResponse { success: true, ... })).into_response()
//   - DataError::FailedQuery → BAD_REQUEST with "Email already taken" message
//   - Look up: validator::Validate, DataError variants, AuthResponse struct
//
// login:
//   - Validate form the same way as signup
//   - match User::authenticate(&app_state.pool, ...).await { Ok(user_id) => ... }
//   - session.insert("authenticated_user_id", user_id).await?
//   - On Err: UNAUTHORIZED with "Invalid credentials"
//   - Look up: tower_sessions::Session::insert, Session::delete
//
// logout:
//   - session.delete().await?
//   - Return Ok((StatusCode::OK, Json(AuthResponse { is_authenticated: false, ... })).into_response())
