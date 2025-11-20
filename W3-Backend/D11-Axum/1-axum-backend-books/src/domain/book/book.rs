use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};

use crate::domain::book::dto::{CreateBookDto, Pagination, UpdateBookDto};
use crate::domain::book::error::BookApiError;
use crate::utils::db::DbArcRwLock;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Book {
    pub id: i32,
    pub title: String,
    pub author: String,
    pub year: u16,
}

impl Book {
    fn handle_book_not_found(_id: i32) -> impl IntoResponse {
        // TODO: Return NOT_FOUND with error message
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    pub async fn get_all(_pagination: Query<Pagination>, _db: State<DbArcRwLock>) -> impl IntoResponse {
        // TODO: Implement get_all
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    pub async fn update(
        _path: Path<i32>,
        _db: State<DbArcRwLock>,
        _input: Json<UpdateBookDto>,
    ) -> impl IntoResponse {
        // TODO: Implement update
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    pub async fn get_by_id(_path: Path<i32>, _db: State<DbArcRwLock>) -> impl IntoResponse {
        // TODO: Implement get_by_id
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    pub async fn create(_db: State<DbArcRwLock>, _input: Json<CreateBookDto>) -> impl IntoResponse {
        // TODO: Implement create
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    pub async fn delete(_path: Path<i32>, _db: State<DbArcRwLock>) -> impl IntoResponse {
        // TODO: Implement delete
        StatusCode::NOT_IMPLEMENTED.into_response()
    }
}
