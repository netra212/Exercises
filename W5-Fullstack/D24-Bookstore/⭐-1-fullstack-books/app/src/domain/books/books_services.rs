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

    let app_state = use_app_state()?;

    let books = BooksDb::get_all(&app_state.pool)
        .await
        .map_err(ServerFnError::new)?;

    Ok(books)
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[server(AddBook)]
pub async fn add_book(input: BookForm) -> Result<BookDto, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::books::books_db::BooksDb};

    // Validate on backend
    input
        .validate()
        .map_err(|e| ServerFnError::new(format!("Validation error: {e}")))?;

    let app_state = use_app_state()?;

    let img_url = if input.img_url.is_empty() {
        None
    } else {
        Some(input.img_url)
    };

    let book = BooksDb::add(
        &app_state.pool,
        input.title,
        input.author,
        input.year as i32,
        img_url,
    )
    .await
    .map_err(ServerFnError::new)?;

    Ok(book)
}

#[server(DeleteBook)]
pub async fn delete_book(unid: Unid<BooksPk>) -> Result<Unid<BooksPk>, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::books::books_db::BooksDb};

    let app_state = use_app_state()?;

    let book_unid = BooksDb::delete(&app_state.pool, unid)
        .await
        .map_err(ServerFnError::new)?;

    Ok(book_unid)
}
