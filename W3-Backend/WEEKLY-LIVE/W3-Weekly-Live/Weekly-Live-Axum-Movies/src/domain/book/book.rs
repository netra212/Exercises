use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::app_state::AppState;
use crate::domain::book::dto::{CreateBookDto, DeleteBookResult, UpdateBookDto};
use crate::domain::book::error::BookError;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct Book {
    pub id: i32,
    pub title: String,
    pub author: String,
    pub year: i16,
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn validate_year(year: i16) -> Result<(), BookError> {
    if !(1800..=2100).contains(&year) {
        return Err(BookError::InvalidYear(year));
    }
    Ok(())
}

impl Book {
    pub async fn get_all(app_state: State<AppState>) -> Result<Json<Vec<Book>>, BookError> {
        let books = sqlx::query_as!(
            Book,
            r#"
                SELECT *
                FROM books
                ORDER BY id DESC
            "#
        )
        .fetch_all(&app_state.pool)
        .await?;

        Ok(Json(books))
    }

    pub async fn get_by_id(Path(id): Path<i32>, app_state: State<AppState>) -> Result<Json<Book>, BookError> {
        let book = sqlx::query_as!(
            Book,
            r#"
                SELECT *
                FROM books
                WHERE id = $1
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => BookError::NotFound(id),
            _ => BookError::Database(err),
        })?;

        Ok(Json(book))
    }

    pub async fn create(
        app_state: State<AppState>,
        Json(body): Json<CreateBookDto>,
    ) -> Result<(StatusCode, Json<Book>), BookError> {
        validate_year(body.year)?;

        let book = sqlx::query_as!(
            Book,
            r#"
                INSERT INTO books (title, author, year)
                VALUES ($1, $2, $3)
                RETURNING *
            "#,
            body.title,
            body.author,
            body.year
        )
        .fetch_one(&app_state.pool)
        .await?;

        Ok((StatusCode::CREATED, Json(book)))
    }

    pub async fn update(
        Path(id): Path<i32>,
        app_state: State<AppState>,
        Json(body): Json<UpdateBookDto>,
    ) -> Result<Json<Book>, BookError> {
        if let Some(year) = body.year {
            validate_year(year)?;
        }

        let book = sqlx::query_as!(
            Book,
            r#"
                UPDATE books
                SET title = COALESCE($1, title),
                    author = COALESCE($2, author),
                    year = COALESCE($3, year)
                WHERE id = $4
                RETURNING *
            "#,
            body.title,
            body.author,
            body.year,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => BookError::NotFound(id),
            _ => BookError::Database(err),
        })?;

        Ok(Json(book))
    }

    pub async fn delete(
        Path(id): Path<i32>,
        app_state: State<AppState>,
    ) -> Result<Json<DeleteBookResult>, BookError> {
        let result = sqlx::query_as!(
            DeleteBookResult,
            r#"
                DELETE FROM books
                WHERE id = $1
                RETURNING id
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => BookError::NotFound(id),
            _ => BookError::Database(err),
        })?;

        Ok(Json(result))
    }
}
