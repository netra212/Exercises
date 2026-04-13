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
        app_state: State<AppState>,
        Json(body): Json<CreateUrl>,
    ) -> Result<impl IntoResponse, AppError> {
        if !Self::is_valid_url(&body.original_url) {
            return Err(AppError::InvalidUrl);
        }

        let short_code = nanoid!(6);

        let record = sqlx::query_as!(
            CreateUrlRecord,
            r#"
                INSERT INTO urls (original_url, short_code)
                VALUES ($1, $2)
                RETURNING short_code, original_url
            "#,
            body.original_url,
            short_code
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to create short URL: {}", e);
            AppError::from(e)
        })?;

        let response = CreateUrlResponse::from(record);
        Ok((StatusCode::CREATED, Json(response)))
    }

    pub async fn redirect_to_url(
        Path(short_code): Path<String>,
        app_state: State<AppState>,
    ) -> Result<impl IntoResponse, AppError> {
        let record = sqlx::query_as!(
            RedirectRecord,
            r#"
                UPDATE urls
                SET click_count = click_count + 1,
                    updated_at = NOW()
                WHERE short_code = $1
                RETURNING original_url
            "#,
            short_code
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                AppError::NotFound(format!("Short URL '{}' not found", short_code))
            }
            _ => {
                tracing::error!("Failed to redirect: {}", e);
                AppError::from(e)
            }
        })?;

        Ok(Redirect::permanent(&record.original_url))
    }

    pub async fn get_url_stats(
        Path(short_code): Path<String>,
        app_state: State<AppState>,
    ) -> Result<impl IntoResponse, AppError> {
        let stats = sqlx::query_as!(
            UrlStats,
            r#"
                SELECT short_code, original_url, click_count, created_at
                FROM urls
                WHERE short_code = $1
            "#,
            short_code
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                AppError::NotFound(format!("Short URL '{}' not found", short_code))
            }
            _ => {
                tracing::error!("Failed to get URL stats: {}", e);
                AppError::from(e)
            }
        })?;

        Ok(Json(stats))
    }

    fn is_valid_url(url: &str) -> bool {
        url.starts_with("http://") || url.starts_with("https://")
    }
}
