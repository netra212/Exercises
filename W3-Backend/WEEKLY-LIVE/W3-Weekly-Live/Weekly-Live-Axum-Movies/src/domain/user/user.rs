use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::app_state::AppState;
use crate::domain::user::dto::{CreateUserDto, DeleteUserResult, UpdateUserDto};
use crate::domain::user::error::UserError;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub email: String,
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn handle_unique_constraint_error(
    err: sqlx::Error,
    username: &str,
    email: &str,
) -> UserError {
    if let sqlx::Error::Database(ref db_err) = err {
        if db_err.is_unique_violation() {
            if let Some(constraint) = db_err.constraint() {
                if constraint.contains("username") {
                    return UserError::DuplicateUsername(username.to_string());
                }
                if constraint.contains("email") {
                    return UserError::DuplicateEmail(email.to_string());
                }
            }
        }
    }
    UserError::Database(err)
}

impl User {
    pub async fn get_all(app_state: State<AppState>) -> Result<Json<Vec<User>>, UserError> {
        let users = sqlx::query_as!(
            User,
            r#"
                SELECT *
                FROM users
                ORDER BY id DESC
            "#
        )
        .fetch_all(&app_state.pool)
        .await?;

        Ok(Json(users))
    }

    pub async fn get_by_id(Path(id): Path<i32>, app_state: State<AppState>) -> Result<Json<User>, UserError> {
        let user = sqlx::query_as!(
            User,
            r#"
                SELECT *
                FROM users
                WHERE id = $1
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => UserError::NotFound(id),
            _ => UserError::Database(err),
        })?;

        Ok(Json(user))
    }

    pub async fn create(
        app_state: State<AppState>,
        Json(body): Json<CreateUserDto>,
    ) -> Result<(StatusCode, Json<User>), UserError> {
        let user = sqlx::query_as!(
            User,
            r#"
                INSERT INTO users (username, email)
                VALUES ($1, $2)
                RETURNING *
            "#,
            body.username,
            body.email
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| handle_unique_constraint_error(err, &body.username, &body.email))?;

        Ok((StatusCode::CREATED, Json(user)))
    }

    pub async fn update(
        Path(id): Path<i32>,
        app_state: State<AppState>,
        Json(body): Json<UpdateUserDto>,
    ) -> Result<Json<User>, UserError> {
        let user = sqlx::query_as!(
            User,
            r#"
                UPDATE users
                SET username = COALESCE($1, username),
                    email = COALESCE($2, email)
                WHERE id = $3
                RETURNING *
            "#,
            body.username.clone(),
            body.email.clone(),
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => UserError::NotFound(id),
            _ => handle_unique_constraint_error(
                err,
                body.username.as_deref().unwrap_or(""),
                body.email.as_deref().unwrap_or(""),
            ),
        })?;

        Ok(Json(user))
    }

    pub async fn delete(
        Path(id): Path<i32>,
        app_state: State<AppState>,
    ) -> Result<Json<DeleteUserResult>, UserError> {
        let result = sqlx::query_as!(
            DeleteUserResult,
            r#"
                DELETE FROM users
                WHERE id = $1
                RETURNING id
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => UserError::NotFound(id),
            _ => UserError::Database(err),
        })?;

        Ok(Json(result))
    }
}
