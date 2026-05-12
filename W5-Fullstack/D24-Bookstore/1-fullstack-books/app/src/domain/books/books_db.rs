use sqlx::{PgPool, query_as};

use super::books_services::BookDto;
use super::pk::BooksPk;
use crate::utils::types::unid::Unid;

pub struct BooksDb {}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

impl BooksDb {
    pub async fn get_all(_pool: &PgPool) -> Result<Vec<BookDto>, sqlx::Error> {
        // TODO: Query all books from app_schema.books and return them
        todo!();
    }

    pub async fn add(
        _pool: &PgPool,
        _title: String,
        _author: String,
        _year: i32,
        _img_url: Option<String>,
    ) -> Result<BookDto, sqlx::Error> {
        // TODO: Insert a new book into app_schema.books and return it
        todo!();
    }

    pub async fn delete(_pool: &PgPool, _unid: Unid<BooksPk>) -> Result<Unid<BooksPk>, sqlx::Error> {
        // TODO: Delete the book by unid from app_schema.books and return the deleted unid
        todo!();
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// get_all:
//   - Look up: query_as! macro, fetch_all
//
// add:
//   - Think about how to get the inserted row back immediately
//   - img_url is Option<String> — sqlx handles nullable columns naturally
//   - Look up: INSERT ... RETURNING, fetch_one
//
// delete:
//   - Use query! (not query_as!) since you only need the unid back
//   - You'll need to convert the raw result into Unid<BooksPk>
//   - Look up: DELETE ... RETURNING, .into()
