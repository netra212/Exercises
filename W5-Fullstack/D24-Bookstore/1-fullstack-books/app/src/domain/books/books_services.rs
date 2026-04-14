use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use validator::Validate;

use crate::{domain::books::pk::BooksPk, utils::types::unid::Unid};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct BookDto {
    pub unid: Unid<BooksPk>,
    pub title: String,
    pub author: String,
    pub year: i32,
    pub img_url: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Validate)]
pub struct BookForm {
    #[validate(length(min = 3, message = "Title must be at least 3 characters."))]
    pub title: String,
    #[validate(length(min = 3, message = "Author must be at least 3 characters."))]
    pub author: String,
    #[validate(range(
        min = 1000,
        max = 2100,
        message = "Year must be between 1000 and 2100."
    ))]
    pub year: u32,
    pub img_url: String,
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[server(GetBooks)]
pub async fn get_books() -> Result<Vec<BookDto>, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::books::books_db::BooksDb};

    // TODO: Get app_state, call BooksDb::get_all, return Ok(books)
    todo!();
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[server(AddBook)]
pub async fn add_book(input: BookForm) -> Result<BookDto, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::books::books_db::BooksDb};

    let _ = input; // Prevent unused variable warning

    // TODO: Validate the input, convert img_url to Option<String>, call BooksDb::add, return Ok(book)
    todo!();
}

#[server(DeleteBook)]
pub async fn delete_book(unid: Unid<BooksPk>) -> Result<Unid<BooksPk>, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::books::books_db::BooksDb};

    let _ = unid; // Prevent unused variable warning

    // TODO: Get app_state, call BooksDb::delete with unid, return Ok(book_unid)
    todo!();
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// get_books / delete_book:
//   - Same pattern as todos: get app_state, call BooksDb method, convert error with map_err
//
// add_book:
//   - Validate first with the Validate trait before hitting the DB
//   - An empty img_url string should become None, non-empty becomes Some
//   - Look up: validator::Validate, use_app_state, ServerFnError::new
