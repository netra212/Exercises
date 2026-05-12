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


impl Book {
    pub async fn get_all(_app_state: State<AppState>) -> Result<Json<Vec<Book>>, BookError> {
        // TODO: Query all books ordered by id DESC and return them as JSON
        todo!()
    }

    pub async fn get_by_id(_path: Path<i32>, _app_state: State<AppState>) -> Result<Json<Book>, BookError> {
        // TODO: Query a book by id, returning NotFound if it doesn't exist
        todo!()
    }

    pub async fn create(
        _app_state: State<AppState>,
        _body: Json<CreateBookDto>,
    ) -> Result<(StatusCode, Json<Book>), BookError> {
        // TODO: Insert a new book and return it with 201 Created status
        todo!()
    }

    pub async fn update(
        _path: Path<i32>,
        _app_state: State<AppState>,
        _body: Json<UpdateBookDto>,
    ) -> Result<Json<Book>, BookError> {
        // TODO: Update a book's fields (partial update), returning NotFound if it doesn't exist
        todo!()
    }

    pub async fn delete(
        _path: Path<i32>,
        _app_state: State<AppState>,
    ) -> Result<Json<DeleteBookResult>, BookError> {
        // TODO: Delete a book by id and return the deleted id, or NotFound if missing
        todo!()
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// get_all:
//   - sqlx::query_as!(Book, "SELECT * FROM books ORDER BY id DESC")
//       .fetch_all(&app_state.pool).await?
//   - Look up: query_as!, fetch_all, ? operator with BookError
//
// get_by_id:
//   - sqlx::query_as!(Book, "SELECT * FROM books WHERE id = $1", path.0)
//       .fetch_optional(&app_state.pool).await?
//       .ok_or(BookError::NotFound(path.0))
//   - Look up: fetch_optional, ok_or, Path extractor
//
// create:
//   - sqlx::query_as!(Book, "INSERT INTO books (title, author, year) VALUES ($1, $2, $3) RETURNING *", ...)
//       .fetch_one(&app_state.pool).await?
//   - Return (StatusCode::CREATED, Json(book))
//   - Look up: INSERT ... RETURNING *, fetch_one, StatusCode::CREATED
//
// update:
//   - Use COALESCE($1, title) to only update provided fields
//   - "UPDATE books SET title = COALESCE($1, title), ... WHERE id = $4 RETURNING *"
//   - Look up: COALESCE, UpdateBookDto optional fields, fetch_optional + ok_or
//
// delete:
//   - "DELETE FROM books WHERE id = $1 RETURNING id"
//   - sqlx::query_as!(DeleteBookResult, ...).fetch_optional(...).await?
//   - Look up: DELETE ... RETURNING, fetch_optional, ok_or
