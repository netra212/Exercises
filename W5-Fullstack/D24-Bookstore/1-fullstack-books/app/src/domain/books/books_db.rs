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
        // TODO: Implement get_all using query_as! macro
        // TODO: SELECT unid, title, author, year, img_url, created_at, updated_at FROM app_schema.books
        // TODO: Use .fetch_all(pool).await
        todo!();
    }

    pub async fn add(
        _pool: &PgPool,
        _title: String,
        _author: String,
        _year: i32,
        _img_url: Option<String>,
    ) -> Result<BookDto, sqlx::Error> {
        // TODO: Implement add using query_as! macro
        // TODO: INSERT INTO app_schema.books (title, author, year, img_url) VALUES ($1, $2, $3, $4)
        // TODO: RETURNING unid, title, author, year, img_url, created_at, updated_at
        // TODO: Use .fetch_one(pool).await
        todo!();
    }

    pub async fn delete(_pool: &PgPool, _unid: Unid<BooksPk>) -> Result<Unid<BooksPk>, sqlx::Error> {
        // TODO: Implement delete using sqlx::query! macro
        // TODO: DELETE FROM app_schema.books WHERE unid = $1
        // TODO: RETURNING unid
        // TODO: Use .fetch_one(pool).await?
        // TODO: Convert result.unid to Unid<BooksPk> using .into() and return Ok
        todo!();
    }
}
