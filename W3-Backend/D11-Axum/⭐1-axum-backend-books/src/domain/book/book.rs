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


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


impl Book {
    fn handle_book_not_found(id: i32) -> impl IntoResponse {
        (StatusCode::NOT_FOUND, Json(BookApiError { error: format!("Book with id {} not found", id) }))
    }

    pub async fn get_all(pagination: Query<Pagination>, State(db): State<DbArcRwLock>) -> impl IntoResponse {
        let books = db.read().unwrap();

        let mut books = books.values().cloned().collect::<Vec<_>>();
        books.sort_by_key(|book| book.id);

        let books = books
            .into_iter()
            .skip(pagination.offset.unwrap_or(0))
            .take(pagination.limit.unwrap_or(usize::MAX))
            .collect::<Vec<_>>();

        Json(books)
    }

    pub async fn get_by_id(Path(id): Path<i32>, State(db): State<DbArcRwLock>) -> impl IntoResponse {
        let books = db.read().unwrap();

        match books.get(&id) {
            Some(book) => Json(book.clone()).into_response(),
            None => Self::handle_book_not_found(id).into_response(),
        }
    }

    /* ========================================================== */
    /*                     ✨ FUNCTIONS ✨                        */
    /* ========================================================== */

    pub async fn create(State(db): State<DbArcRwLock>, Json(input): Json<CreateBookDto>) -> impl IntoResponse {
        let mut books = db.write().unwrap();
        let id = books.len() as i32 + 1;

        let book = Book { id, title: input.title, author: input.author, year: input.year };

        books.insert(book.id, book.clone());

        (StatusCode::CREATED, Json(book))
    }

    pub async fn update(
        Path(id): Path<i32>,
        State(db): State<DbArcRwLock>,
        Json(input): Json<UpdateBookDto>,
    ) -> impl IntoResponse {
        let mut book = {
            let books = db.read().unwrap();
            match books.get(&id).cloned() {
                Some(book) => book,
                None => return Self::handle_book_not_found(id).into_response(),
            }
        };

        if let Some(title) = input.title {
            book.title = title;
        }

        if let Some(author) = input.author {
            book.author = author;
        }

        if let Some(year) = input.year {
            book.year = year;
        }

        db.write().unwrap().insert(book.id, book.clone());

        Json(book).into_response()
    }

    pub async fn delete(Path(id): Path<i32>, State(db): State<DbArcRwLock>) -> impl IntoResponse {
        if db.write().unwrap().remove(&id).is_some() {
            StatusCode::NO_CONTENT.into_response()
        } else {
            Self::handle_book_not_found(id).into_response()
        }
    }
}
