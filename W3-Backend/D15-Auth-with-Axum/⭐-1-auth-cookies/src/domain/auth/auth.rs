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
        Extension(current_user): Extension<CurrentUser>,
        State(app_state): State<AppState>,
        Json(user_form): Json<AuthFormDto>,
    ) -> Result<Response, AppError> {
        if user_form.validate().is_err() {
            return Ok((
                StatusCode::BAD_REQUEST,
                Json(AuthResponse {
                    is_authenticated: current_user.is_authenticated,
                    success: false,
                    errors: Some(AuthFieldErrors {
                        email: Some("Invalid email".to_string()),
                        password: Some("Invalid password".to_string()),
                    }),
                }),
            )
                .into_response());
        }

        match User::create(&app_state.pool, &user_form.email, &user_form.password).await {
            Ok(_) => Ok((
                StatusCode::CREATED,
                Json(AuthResponse {
                    is_authenticated: current_user.is_authenticated,
                    success: true,
                    errors: None,
                }),
            )
                .into_response()),
            Err(DataError::FailedQuery(e)) => {
                tracing::error!("Failed to create user: {}", e);
                Ok((
                    StatusCode::BAD_REQUEST,
                    Json(AuthResponse {
                        is_authenticated: current_user.is_authenticated,
                        success: false,
                        errors: Some(AuthFieldErrors {
                            email: Some("Failed to create user".to_string()),
                            password: None,
                        }),
                    }),
                )
                    .into_response())
            }
            Err(err) => Err(err.into()),
        }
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
        Extension(current_user): Extension<CurrentUser>,
        State(app_state): State<AppState>,
        Extension(session): Extension<Session>,
        Json(user_form): Json<AuthFormDto>,
    ) -> Result<Response, AppError> {
        if user_form.validate().is_err() {
            return Ok((
                StatusCode::BAD_REQUEST,
                Json(AuthResponse {
                    is_authenticated: current_user.is_authenticated,
                    success: false,
                    errors: Some(AuthFieldErrors {
                        email: Some("Invalid email".to_string()),
                        password: Some("Invalid password".to_string()),
                    }),
                }),
            )
                .into_response());
        }

        match User::authenticate(&app_state.pool, &user_form.email, &user_form.password).await {
            Ok(user_id) => {
                session.insert("authenticated_user_id", user_id).await?;
                Ok((
                    StatusCode::OK,
                    Json(AuthResponse {
                        is_authenticated: true,
                        success: true,
                        errors: None,
                    }),
                )
                    .into_response())
            }
            Err(_) => Ok((
                StatusCode::UNAUTHORIZED,
                Json(AuthResponse {
                    is_authenticated: false,
                    success: false,
                    errors: Some(AuthFieldErrors {
                        email: Some("Invalid credentials".to_string()),
                        password: None,
                    }),
                }),
            )
                .into_response()),
        }
    }

    pub async fn logout(
        Extension(session): Extension<Session>,
    ) -> Result<Response, AppError> {
        session.delete().await?;
        Ok((
            StatusCode::OK,
            Json(AuthResponse {
                is_authenticated: false,
                success: true,
                errors: None,
            }),
        )
            .into_response())
    }
}
