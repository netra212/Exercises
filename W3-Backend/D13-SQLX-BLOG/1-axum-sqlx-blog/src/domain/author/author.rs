use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

use crate::app_state::AppState;
use crate::domain::author::dto::{CreateAuthorDto, DeleteAuthorResult, UpdateAuthorDto};
use crate::domain::author::error::AuthorError;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Author {
    pub id: i32,
    pub name: String,
    #[serde(with = "time::serde::iso8601")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::iso8601")]
    pub updated_at: OffsetDateTime,
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


impl Author {
    pub async fn get_all(app_state: State<AppState>) -> Result<Json<Vec<Author>>, AuthorError> {
        let authors = sqlx::query_as!(
            Author,
            r#"
                SELECT id, name, created_at, updated_at 
                FROM authors 
                ORDER BY created_at DESC
            "#
        )
        .fetch_all(&app_state.pool)
        .await?;

        Ok(Json(authors))
    }

    pub async fn get_by_id(Path(id): Path<i32>, app_state: State<AppState>) -> Result<Json<Author>, AuthorError> {
        let author = sqlx::query_as!(
            Author,
            r#"
                SELECT id, name, created_at, updated_at 
                FROM authors 
                WHERE id = $1
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AuthorError::NotFound(id),
            _ => AuthorError::Database(e),
        })?;

        Ok(Json(author))
    }

    pub async fn create(
        _app_state: State<AppState>,
        _body: Json<CreateAuthorDto>,
    ) -> Result<(StatusCode, Json<Author>), AuthorError> {
        // TODO: Implement create using sqlx::query_as! with INSERT INTO authors
        // TODO: Use RETURNING id, name, created_at, updated_at to get the created author
        // TODO: Return StatusCode::CREATED with the author
        todo!()
    }

    pub async fn update(
        _path: Path<i32>,
        _app_state: State<AppState>,
        _body: Json<UpdateAuthorDto>,
    ) -> Result<Json<Author>, AuthorError> {
        // TODO: Implement update using sqlx::query_as! with UPDATE authors
        // TODO: Use COALESCE($1, name) for partial updates
        // TODO: Update updated_at to NOW()
        // TODO: Use .map_err to handle RowNotFound error
        todo!()
    }

    pub async fn delete(
        _path: Path<i32>,
        _app_state: State<AppState>,
    ) -> Result<Json<DeleteAuthorResult>, AuthorError> {
        // TODO: Implement delete using sqlx::query_as! with DELETE FROM authors
        // TODO: Use RETURNING id to get the deleted author id
        // TODO: Use .map_err to handle RowNotFound error
        todo!()
    }
}
