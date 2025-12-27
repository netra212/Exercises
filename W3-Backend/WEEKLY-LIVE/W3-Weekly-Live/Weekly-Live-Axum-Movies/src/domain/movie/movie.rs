use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::app_state::AppState;
use crate::domain::actor::actor::Actor;
use crate::domain::movie::dto::{
    AddActorDto, CreateMovieDto, DeleteMovieResult, MovieActorResult, UpdateMovieDto,
};
use crate::domain::movie::error::MovieError;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct Movie {
    pub id: i32,
    pub title: String,
    pub release_year: Option<i16>,
    pub director: Option<String>,
    pub genre_id: Option<i32>,
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn validate_release_year(year: i16) -> Result<(), MovieError> {
    if !(1800..=2100).contains(&year) {
        return Err(MovieError::InvalidReleaseYear(year));
    }
    Ok(())
}

async fn validate_genre_exists(pool: &sqlx::PgPool, genre_id: i32) -> Result<(), MovieError> {
    sqlx::query!("SELECT id FROM genres WHERE id = $1", genre_id)
        .fetch_one(pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => MovieError::GenreNotFound(genre_id),
            _ => MovieError::Database(err),
        })?;
    Ok(())
}

impl Movie {
    pub async fn get_all(app_state: State<AppState>) -> Result<Json<Vec<Movie>>, MovieError> {
        let movies = sqlx::query_as!(
            Movie,
            r#"
                SELECT *
                FROM movies
                ORDER BY id DESC
            "#
        )
        .fetch_all(&app_state.pool)
        .await?;

        Ok(Json(movies))
    }

    pub async fn get_by_id(Path(id): Path<i32>, app_state: State<AppState>) -> Result<Json<Movie>, MovieError> {
        let movie = sqlx::query_as!(
            Movie,
            r#"
                SELECT *
                FROM movies
                WHERE id = $1
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => MovieError::NotFound(id),
            _ => MovieError::Database(err),
        })?;

        Ok(Json(movie))
    }

    pub async fn create(
        app_state: State<AppState>,
        Json(body): Json<CreateMovieDto>,
    ) -> Result<(StatusCode, Json<Movie>), MovieError> {
        if let Some(year) = body.release_year {
            validate_release_year(year)?;
        }
        if let Some(genre_id) = body.genre_id {
            validate_genre_exists(&app_state.pool, genre_id).await?;
        }

        let movie = sqlx::query_as!(
            Movie,
            r#"
                INSERT INTO movies (title, release_year, director, genre_id)
                VALUES ($1, $2, $3, $4)
                RETURNING *
            "#,
            body.title,
            body.release_year,
            body.director,
            body.genre_id
        )
        .fetch_one(&app_state.pool)
        .await?;

        Ok((StatusCode::CREATED, Json(movie)))
    }

    pub async fn update(
        Path(id): Path<i32>,
        app_state: State<AppState>,
        Json(body): Json<UpdateMovieDto>,
    ) -> Result<Json<Movie>, MovieError> {
        if let Some(year) = body.release_year {
            validate_release_year(year)?;
        }
        if let Some(genre_id) = body.genre_id {
            validate_genre_exists(&app_state.pool, genre_id).await?;
        }

        let movie = sqlx::query_as!(
            Movie,
            r#"
                UPDATE movies
                SET title = COALESCE($1, title),
                    release_year = COALESCE($2, release_year),
                    director = COALESCE($3, director),
                    genre_id = COALESCE($4, genre_id)
                WHERE id = $5
                RETURNING *
            "#,
            body.title,
            body.release_year,
            body.director,
            body.genre_id,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => MovieError::NotFound(id),
            _ => MovieError::Database(err),
        })?;

        Ok(Json(movie))
    }

    pub async fn delete(
        Path(id): Path<i32>,
        app_state: State<AppState>,
    ) -> Result<Json<DeleteMovieResult>, MovieError> {
        let result = sqlx::query_as!(
            DeleteMovieResult,
            r#"
                DELETE FROM movies
                WHERE id = $1
                RETURNING id
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => MovieError::NotFound(id),
            _ => MovieError::Database(err),
        })?;

        Ok(Json(result))
    }

    pub async fn get_actors(
        Path(movie_id): Path<i32>,
        app_state: State<AppState>,
    ) -> Result<Json<Vec<Actor>>, MovieError> {
        // First check if movie exists
        sqlx::query!("SELECT id FROM movies WHERE id = $1", movie_id)
            .fetch_one(&app_state.pool)
            .await
            .map_err(|err| match err {
                sqlx::Error::RowNotFound => MovieError::NotFound(movie_id),
                _ => MovieError::Database(err),
            })?;

        let actors = sqlx::query_as!(
            Actor,
            r#"
                SELECT a.*
                FROM actors a
                INNER JOIN movie_actors ma ON a.id = ma.actor_id
                WHERE ma.movie_id = $1
                ORDER BY a.name
            "#,
            movie_id
        )
        .fetch_all(&app_state.pool)
        .await?;

        Ok(Json(actors))
    }

    pub async fn add_actor(
        Path(movie_id): Path<i32>,
        app_state: State<AppState>,
        Json(body): Json<AddActorDto>,
    ) -> Result<(StatusCode, Json<MovieActorResult>), MovieError> {
        // Check if movie exists
        sqlx::query!("SELECT id FROM movies WHERE id = $1", movie_id)
            .fetch_one(&app_state.pool)
            .await
            .map_err(|err| match err {
                sqlx::Error::RowNotFound => MovieError::NotFound(movie_id),
                _ => MovieError::Database(err),
            })?;

        // Check if actor exists
        sqlx::query!("SELECT id FROM actors WHERE id = $1", body.actor_id)
            .fetch_one(&app_state.pool)
            .await
            .map_err(|err| match err {
                sqlx::Error::RowNotFound => MovieError::ActorNotFound(body.actor_id),
                _ => MovieError::Database(err),
            })?;

        sqlx::query!(
            r#"
                INSERT INTO movie_actors (movie_id, actor_id)
                VALUES ($1, $2)
                ON CONFLICT DO NOTHING
            "#,
            movie_id,
            body.actor_id
        )
        .execute(&app_state.pool)
        .await?;

        Ok((
            StatusCode::CREATED,
            Json(MovieActorResult {
                movie_id,
                actor_id: body.actor_id,
            }),
        ))
    }

    pub async fn remove_actor(
        Path((movie_id, actor_id)): Path<(i32, i32)>,
        app_state: State<AppState>,
    ) -> Result<Json<MovieActorResult>, MovieError> {
        let result = sqlx::query!(
            r#"
                DELETE FROM movie_actors
                WHERE movie_id = $1 AND actor_id = $2
            "#,
            movie_id,
            actor_id
        )
        .execute(&app_state.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(MovieError::ActorNotInMovie { movie_id, actor_id });
        }

        Ok(Json(MovieActorResult { movie_id, actor_id }))
    }
}
