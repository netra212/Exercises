use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

use crate::app_state::AppState;
use crate::common::api_response::ApiResponse;
use crate::domain::error::app_error::AppError;
use crate::domain::user::current_user::CurrentUser;
use crate::domain::xxx_todos::data::TodosData;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Todo {
    pub id: i32,
    pub text: String,
    #[serde(with = "time::serde::iso8601")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::iso8601")]
    pub updated_at: OffsetDateTime,
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


impl Todo {
    pub async fn get_all(
        Extension(current_user): Extension<CurrentUser>,
        app_state: State<AppState>,
    ) -> Result<Response, AppError> {
        // Check if user is authenticated
        if !current_user.is_authenticated {
            return Err(AppError::Unauthorized);
        }

        let todos = sqlx::query_as!(
            Todo,
            r#"
                SELECT * 
                FROM todos 
                ORDER BY created_at DESC
            "#
        )
        .fetch_all(&app_state.pool)
        .await
        .map_err(AppError::Sqlx)?;

        let data = TodosData {
            is_authenticated: current_user.is_authenticated,
            todos,
        };

        let response = ApiResponse {
            success: true,
            data: Some(data),
            error: None,
        };

        Ok((StatusCode::OK, Json(response)).into_response())
    }
}
