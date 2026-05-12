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
use crate::domain::xxx_books::data::BooksData;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Book {
    pub id: i32,
    pub title: String,
    pub author: String,
    pub isbn: Option<String>,
    pub pages: Option<i32>,
    #[serde(with = "time::serde::iso8601")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::iso8601")]
    pub updated_at: OffsetDateTime,
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


impl Book {
    pub async fn get_all(
        Extension(current_user): Extension<CurrentUser>,
        app_state: State<AppState>,
    ) -> Result<Response, AppError> {
        // Check if user is authenticated
        if !current_user.is_authenticated {
            return Err(AppError::Unauthorized);
        }

        let books = sqlx::query_as!(
            Book,
            r#"
                SELECT * 
                FROM books 
                ORDER BY created_at DESC
            "#
        )
        .fetch_all(&app_state.pool)
        .await
        .map_err(AppError::Sqlx)?;

        let data = BooksData {
            is_authenticated: current_user.is_authenticated,
            books,
        };

        let response = ApiResponse {
            success: true,
            data: Some(data),
            error: None,
        };

        Ok((StatusCode::OK, Json(response)).into_response())
    }
}
