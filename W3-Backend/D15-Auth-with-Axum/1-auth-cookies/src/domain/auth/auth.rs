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
    pub async fn signup_form(Extension(current_user): Extension<CurrentUser>) -> Response {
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

    pub async fn signup(
        Extension(_current_user): Extension<CurrentUser>,
        State(_app_state): State<AppState>,
        Json(_user_form): Json<AuthFormDto>,
    ) -> Result<Response, AppError> {
        // TODO: Validate user_form using .validate()
        // TODO: If validation fails, return BAD_REQUEST with field errors
        // TODO: Call User::create() with pool, email, and password
        // TODO: Handle success case - return CREATED with success response
        // TODO: Handle DataError::FailedQuery case (e.g., duplicate email)
        // TODO: Handle other errors by converting to AppError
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
        // TODO: Validate user_form using .validate()
        // TODO: If validation fails, return BAD_REQUEST with field errors
        // TODO: Call User::authenticate() with pool, email, and password
        // TODO: On success, store user_id in session with key "authenticated_user_id"
        // TODO: Return OK with is_authenticated: true
        // TODO: On failure, return UNAUTHORIZED with "Invalid credentials" error
        todo!()
    }

    pub async fn logout(
        Extension(_session): Extension<Session>,
    ) -> Result<Response, AppError> {
        // TODO: Delete the session
        // TODO: Return OK with is_authenticated: false
        todo!()
    }
}
