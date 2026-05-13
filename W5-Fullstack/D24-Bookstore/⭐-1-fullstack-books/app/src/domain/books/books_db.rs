use sqlx::{PgPool, query_as};

use super::books_services::BookDto;
use super::pk::BooksPk;
use crate::utils::types::unid::Unid;

pub struct BooksDb {}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

impl BooksDb {
    pub async fn get_all(pool: &PgPool) -> Result<Vec<BookDto>, sqlx::Error> {
        query_as!(
            BookDto,
            r#"
                SELECT
                    unid,
                    title,
                    author,
                    year,
                    img_url,
                    created_at,
                    updated_at
                FROM app_schema.books
            "#
        )
        .fetch_all(pool)
        .await
    }

    pub async fn add(
        pool: &PgPool,
        title: String,
        author: String,
        year: i32,
        img_url: Option<String>,
    ) -> Result<BookDto, sqlx::Error> {
        query_as!(
            BookDto,
            r#"
                INSERT INTO app_schema.books (title, author, year, img_url)
                VALUES ($1, $2, $3, $4)
                RETURNING unid, title, author, year, img_url, created_at, updated_at
            "#,
            title,
            author,
            year,
            img_url
        )
        .fetch_one(pool)
        .await
    }

    pub async fn delete(pool: &PgPool, unid: Unid<BooksPk>) -> Result<Unid<BooksPk>, sqlx::Error> {
        let result = sqlx::query!(
            r#"
                DELETE FROM app_schema.books
                WHERE unid = $1
                RETURNING unid
            "#,
            unid.as_ref()
        )
        .fetch_one(pool)
        .await?;

        Ok(result.unid.into())
    }
}
