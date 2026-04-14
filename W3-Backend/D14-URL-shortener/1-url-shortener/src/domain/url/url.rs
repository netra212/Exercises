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
        // TODO: Validate the URL, generate a short code, insert into DB, return 201 Created
        todo!()
    }

    pub async fn redirect_to_url(
        _short_code: Path<String>,
        _app_state: State<AppState>,
    ) -> Result<Redirect, AppError> {
        // TODO: Increment click_count, fetch original_url, return a permanent redirect (or 404)
        todo!()
    }

    pub async fn get_url_stats(
        _short_code: Path<String>,
        _app_state: State<AppState>,
    ) -> Result<Json<UrlStats>, AppError> {
        // TODO: Query the URL record by short_code and return its stats as JSON (or 404)
        todo!()
    }

    fn is_valid_url(url: &str) -> bool {
        url.starts_with("http://") || url.starts_with("https://")
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// create_short_url:
//   - Check is_valid_url(&body.original_url), return AppError::InvalidUrl if false
//   - let short_code = nanoid!(6);
//   - "INSERT INTO urls (original_url, short_code) VALUES ($1, $2) RETURNING short_code, original_url"
//   - Convert CreateUrlRecord to CreateUrlResponse using .into()
//   - Return (StatusCode::CREATED, Json(response))
//
// redirect_to_url:
//   - "UPDATE urls SET click_count = click_count + 1, updated_at = NOW() WHERE short_code = $1 RETURNING original_url"
//   - Use sqlx::query_as!(RedirectRecord, ...).fetch_optional(...).await?
//   - .ok_or(AppError::NotFound(...)) then Redirect::permanent(&record.original_url)
//   - Look up: Redirect::permanent, UPDATE ... RETURNING
//
// get_url_stats:
//   - "SELECT short_code, original_url, click_count, created_at FROM urls WHERE short_code = $1"
//   - sqlx::query_as!(UrlStats, ...).fetch_optional(...).await?
//   - .ok_or(AppError::NotFound(...))
//   - Look up: fetch_optional, UrlStats struct fields
