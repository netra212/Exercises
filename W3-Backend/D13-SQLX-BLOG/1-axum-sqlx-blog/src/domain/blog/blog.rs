use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

use crate::app_state::AppState;
use crate::domain::blog::dto::{CreateBlogDto, DeleteBlogResult, UpdateBlogDto};
use crate::domain::blog::error::BlogError;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Blog {
    pub id: i32,
    pub title: String,
    pub content: String,
    pub author_id: i32,
    #[serde(with = "time::serde::iso8601")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::iso8601")]
    pub updated_at: OffsetDateTime,
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


impl Blog {
    pub async fn get_all(app_state: State<AppState>) -> Result<Json<Vec<Blog>>, BlogError> {
        let blogs = sqlx::query_as!(
            Blog,
            r#"
                SELECT * 
                FROM blogs 
                ORDER BY created_at DESC
            "#
        )
        .fetch_all(&app_state.pool)
        .await?;

        Ok(Json(blogs))
    }

    pub async fn get_by_id(_path: Path<i32>, _app_state: State<AppState>) -> Result<Json<Blog>, BlogError> {
        // TODO: Implement get_by_id using sqlx::query_as! with WHERE id = $1
        // TODO: Use .map_err to handle RowNotFound error
        todo!()
    }

    pub async fn get_all_by_author_id(
        _path: Path<i32>,
        _app_state: State<AppState>,
    ) -> Result<Json<Vec<Blog>>, BlogError> {
        // TODO: Implement get_all_by_author_id using sqlx::query_as!
        // TODO: Filter WHERE author_id = $1 to get blogs by specific author
        // TODO: Order by created_at DESC
        todo!()
    }

    pub async fn create(
        _app_state: State<AppState>,
        _body: Json<CreateBlogDto>,
    ) -> Result<(StatusCode, Json<Blog>), BlogError> {
        // TODO: Implement create using sqlx::query_as! with INSERT INTO blogs
        // TODO: Include title, content, and author_id (foreign key)
        // TODO: Use RETURNING * to get the created blog
        // TODO: Return StatusCode::CREATED with the blog
        todo!()
    }

    pub async fn update(
        _path: Path<i32>,
        _app_state: State<AppState>,
        _body: Json<UpdateBlogDto>,
    ) -> Result<Json<Blog>, BlogError> {
        // TODO: Implement update using sqlx::query_as! with UPDATE blogs
        // TODO: Use COALESCE for partial updates on title, content, and author_id
        // TODO: Update updated_at to NOW()
        // TODO: Use .map_err to handle RowNotFound error
        todo!()
    }

    pub async fn delete(_path: Path<i32>, _app_state: State<AppState>) -> Result<Json<DeleteBlogResult>, BlogError> {
        // TODO: Implement delete using sqlx::query_as! with DELETE FROM blogs
        // TODO: Use RETURNING id to get the deleted blog id
        // TODO: Use .map_err to handle RowNotFound error
        todo!()
    }
}
