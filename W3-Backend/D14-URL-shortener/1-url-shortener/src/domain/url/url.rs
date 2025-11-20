use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect};
use nanoid::nanoid;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

use crate::app_state::AppState;
use crate::domain::url::dtos::{CreateUrl, CreateUrlRecord, CreateUrlResponse, UrlStats};
use crate::domain::url::error::AppError;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Url {
    pub id: i32,
    pub original_url: String,
    pub short_code: String,
    pub click_count: i32,
    #[serde(with = "time::serde::iso8601")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::iso8601")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, FromRow)]
struct RedirectRecord {
    original_url: String,
}

impl Url {
    pub async fn create_short_url(
        _app_state: State<AppState>,
        _body: Json<CreateUrl>,
    ) -> Result<(StatusCode, Json<CreateUrlResponse>), AppError> {
        // TODO: Validate URL using is_valid_url()
        // TODO: Generate short_code using nanoid!(6)
        // TODO: Insert into database using sqlx::query_as! with RETURNING clause
        // TODO: Convert CreateUrlRecord to CreateUrlResponse
        // TODO: Return CREATED status with JSON response
        todo!()
    }

    pub async fn redirect_to_url(
        _short_code: Path<String>,
        _app_state: State<AppState>,
    ) -> Result<Redirect, AppError> {
        // TODO: Update click_count and updated_at using UPDATE query
        // TODO: Use RETURNING to get original_url
        // TODO: Handle RowNotFound error with AppError::NotFound
        // TODO: Return Redirect::permanent to original_url
        todo!()
    }

    pub async fn get_url_stats(
        _short_code: Path<String>,
        _app_state: State<AppState>,
    ) -> Result<Json<UrlStats>, AppError> {
        // TODO: Query URL stats (short_code, original_url, click_count, created_at)
        // TODO: Handle RowNotFound error with AppError::NotFound
        // TODO: Return JSON response with stats
        todo!()
    }

    fn is_valid_url(url: &str) -> bool {
        url.starts_with("http://") || url.starts_with("https://")
    }
}
