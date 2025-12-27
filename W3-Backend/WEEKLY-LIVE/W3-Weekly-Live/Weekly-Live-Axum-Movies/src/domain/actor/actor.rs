use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::app_state::AppState;
use crate::domain::actor::dto::{CreateActorDto, DeleteActorResult, UpdateActorDto};
use crate::domain::actor::error::ActorError;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct Actor {
    pub id: i32,
    pub name: String,
    pub birth_year: Option<i16>,
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn validate_birth_year(year: i16) -> Result<(), ActorError> {
    if !(1800..=2100).contains(&year) {
        return Err(ActorError::InvalidBirthYear(year));
    }
    Ok(())
}

impl Actor {
    pub async fn get_all(app_state: State<AppState>) -> Result<Json<Vec<Actor>>, ActorError> {
        let actors = sqlx::query_as!(
            Actor,
            r#"
                SELECT *
                FROM actors
                ORDER BY id DESC
            "#
        )
        .fetch_all(&app_state.pool)
        .await?;

        Ok(Json(actors))
    }

    pub async fn get_by_id(Path(id): Path<i32>, app_state: State<AppState>) -> Result<Json<Actor>, ActorError> {
        let actor = sqlx::query_as!(
            Actor,
            r#"
                SELECT *
                FROM actors
                WHERE id = $1
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => ActorError::NotFound(id),
            _ => ActorError::Database(err),
        })?;

        Ok(Json(actor))
    }

    pub async fn create(
        app_state: State<AppState>,
        Json(body): Json<CreateActorDto>,
    ) -> Result<(StatusCode, Json<Actor>), ActorError> {
        if let Some(year) = body.birth_year {
            validate_birth_year(year)?;
        }

        let actor = sqlx::query_as!(
            Actor,
            r#"
                INSERT INTO actors (name, birth_year)
                VALUES ($1, $2)
                RETURNING *
            "#,
            body.name,
            body.birth_year
        )
        .fetch_one(&app_state.pool)
        .await?;

        Ok((StatusCode::CREATED, Json(actor)))
    }

    pub async fn update(
        Path(id): Path<i32>,
        app_state: State<AppState>,
        Json(body): Json<UpdateActorDto>,
    ) -> Result<Json<Actor>, ActorError> {
        if let Some(year) = body.birth_year {
            validate_birth_year(year)?;
        }

        let actor = sqlx::query_as!(
            Actor,
            r#"
                UPDATE actors
                SET name = COALESCE($1, name),
                    birth_year = COALESCE($2, birth_year)
                WHERE id = $3
                RETURNING *
            "#,
            body.name,
            body.birth_year,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => ActorError::NotFound(id),
            _ => ActorError::Database(err),
        })?;

        Ok(Json(actor))
    }

    pub async fn delete(
        Path(id): Path<i32>,
        app_state: State<AppState>,
    ) -> Result<Json<DeleteActorResult>, ActorError> {
        let result = sqlx::query_as!(
            DeleteActorResult,
            r#"
                DELETE FROM actors
                WHERE id = $1
                RETURNING id
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => ActorError::NotFound(id),
            _ => ActorError::Database(err),
        })?;

        Ok(Json(result))
    }
}
