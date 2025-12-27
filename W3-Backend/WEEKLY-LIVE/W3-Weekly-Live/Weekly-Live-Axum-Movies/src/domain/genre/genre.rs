use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use strum::{Display, EnumString};

use crate::app_state::AppState;
use crate::domain::genre::dto::{CreateGenreDto, DeleteGenreResult, UpdateGenreDto};
use crate::domain::genre::error::GenreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, sqlx::Type)]
#[sqlx(type_name = "text")]
pub enum GenreName {
    Action,
    Comedy,
    Drama,
    #[serde(rename = "Sci-Fi")]
    #[strum(serialize = "Sci-Fi")]
    #[sqlx(rename = "Sci-Fi")]
    SciFi,
    Horror,
    Romance,
    Thriller,
    Animation,
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct Genre {
    pub id: i32,
    pub name: GenreName,
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

impl Genre {
    pub async fn get_all(app_state: State<AppState>) -> Result<Json<Vec<Genre>>, GenreError> {
        let genres = sqlx::query_as!(
            Genre,
            r#"
                SELECT id, name as "name: GenreName"
                FROM genres
                ORDER BY id DESC
            "#
        )
        .fetch_all(&app_state.pool)
        .await?;

        Ok(Json(genres))
    }

    pub async fn get_by_id(
        Path(id): Path<i32>,
        app_state: State<AppState>,
    ) -> Result<Json<Genre>, GenreError> {
        let genre = sqlx::query_as!(
            Genre,
            r#"
                SELECT id, name as "name: GenreName"
                FROM genres
                WHERE id = $1
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => GenreError::NotFound(id),
            _ => GenreError::Database(err),
        })?;

        Ok(Json(genre))
    }

    pub async fn create(
        app_state: State<AppState>,
        Json(body): Json<CreateGenreDto>,
    ) -> Result<(StatusCode, Json<Genre>), GenreError> {
        let genre = sqlx::query_as!(
            Genre,
            r#"
                INSERT INTO genres (name)
                VALUES ($1)
                RETURNING id, name as "name: GenreName"
            "#,
            body.name as GenreName
        )
        .fetch_one(&app_state.pool)
        .await?;

        Ok((StatusCode::CREATED, Json(genre)))
    }

    pub async fn update(
        Path(id): Path<i32>,
        app_state: State<AppState>,
        Json(body): Json<UpdateGenreDto>,
    ) -> Result<Json<Genre>, GenreError> {
        let genre = sqlx::query_as!(
            Genre,
            r#"
                UPDATE genres
                SET name = COALESCE($1, name)
                WHERE id = $2
                RETURNING id, name as "name: GenreName"
            "#,
            body.name as Option<GenreName>,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => GenreError::NotFound(id),
            _ => GenreError::Database(err),
        })?;

        Ok(Json(genre))
    }

    pub async fn delete(
        Path(id): Path<i32>,
        app_state: State<AppState>,
    ) -> Result<Json<DeleteGenreResult>, GenreError> {
        let result = sqlx::query_as!(
            DeleteGenreResult,
            r#"
                DELETE FROM genres
                WHERE id = $1
                RETURNING id
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => GenreError::NotFound(id),
            _ => GenreError::Database(err),
        })?;

        Ok(Json(result))
    }
}
