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
    fn handle_book_not_found(id: i32) -> impl IntoResponse {
        // TODO: Return 404 NOT_FOUND with a JSON error message describing the missing id
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    pub async fn get_all(pagination: Query<Pagination>, db: State<DbArcRwLock>) -> impl IntoResponse {
        // TODO: Read all books from the HashMap, apply offset/limit pagination, return as JSON
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    pub async fn update(
        path: Path<i32>,
        db: State<DbArcRwLock>,
        input: Json<UpdateBookDto>,
    ) -> impl IntoResponse {
        // TODO: Find the book by id, update only the provided fields, return updated book or 404
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    pub async fn get_by_id(path: Path<i32>, db: State<DbArcRwLock>) -> impl IntoResponse {
        // TODO: Look up the book by id in the HashMap, return it or 404
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    pub async fn create(db: State<DbArcRwLock>, input: Json<CreateBookDto>) -> impl IntoResponse {
        // TODO: Insert a new book with an auto-incremented id, return it with 201 Created
        StatusCode::NOT_IMPLEMENTED.into_response()
    }

    pub async fn delete(path: Path<i32>, db: State<DbArcRwLock>) -> impl IntoResponse {
        // TODO: Remove the book by id from the HashMap, return 204 No Content or 404
        StatusCode::NOT_IMPLEMENTED.into_response()
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// handle_book_not_found:
//   - (StatusCode::NOT_FOUND, Json(BookApiError { error: format!("Book {} not found", id) })).into_response()
//   - Look up: IntoResponse, Json, BookApiError struct
//
// get_all:
//   - db.read().unwrap().values().cloned().collect::<Vec<_>>()
//   - Apply pagination: .skip(offset).take(limit)
//   - Look up: RwLock::read(), HashMap::values(), skip/take on iterators
//
// get_by_id:
//   - db.read().unwrap().get(&path.0).cloned()
//   - Use .map(Json).map(IntoResponse::into_response).unwrap_or_else(|| handle_book_not_found(path.0).into_response())
//   - Look up: HashMap::get, Option::map, unwrap_or_else
//
// create:
//   - db.write().unwrap() to get write lock
//   - Generate new id: max key + 1 (or 1 if empty)
//   - Look up: RwLock::write(), HashMap::insert(), StatusCode::CREATED
//
// update:
//   - db.write().unwrap().get_mut(&path.0) to find the book
//   - Use if let Some(field) = input.title.clone() { book.title = field } for each optional field
//   - Look up: get_mut, Option fields, partial updates
//
// delete:
//   - db.write().unwrap().remove(&path.0)
//   - Return 204 if removed, 404 if not found
//   - Look up: HashMap::remove, StatusCode::NO_CONTENT
