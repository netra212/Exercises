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
        // TODO: Implement get_all using sqlx::query_as! with SELECT * FROM books ORDER BY id DESC
        todo!()
    }

    pub async fn get_by_id(_path: Path<i32>, _app_state: State<AppState>) -> Result<Json<Book>, BookError> {
        // TODO: Implement get_by_id using sqlx::query_as! with WHERE id = $1
        // TODO: Use .map_err to handle RowNotFound error
        todo!()
    }

    pub async fn create(
        _app_state: State<AppState>,
        _body: Json<CreateBookDto>,
    ) -> Result<(StatusCode, Json<Book>), BookError> {
        // TODO: Implement create using sqlx::query_as! with INSERT INTO books
        // TODO: Use RETURNING * to get the created book
        todo!()
    }

    pub async fn update(
        _path: Path<i32>,
        _app_state: State<AppState>,
        _body: Json<UpdateBookDto>,
    ) -> Result<Json<Book>, BookError> {
        // TODO: Implement update using sqlx::query_as! with UPDATE books
        // TODO: Use COALESCE for partial updates
        // TODO: Use .map_err to handle RowNotFound error
        todo!()
    }

    pub async fn delete(
        _path: Path<i32>,
        _app_state: State<AppState>,
    ) -> Result<Json<DeleteBookResult>, BookError> {
        // TODO: Implement delete using sqlx::query_as! with DELETE FROM books
        // TODO: Use RETURNING id to get the deleted book id
        // TODO: Use .map_err to handle RowNotFound error
        todo!()
    }
}
