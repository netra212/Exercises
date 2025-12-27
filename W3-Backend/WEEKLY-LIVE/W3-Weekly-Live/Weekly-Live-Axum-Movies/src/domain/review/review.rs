use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

use crate::app_state::AppState;
use crate::domain::review::dto::{CreateReviewDto, DeleteReviewResult, UpdateReviewDto};
use crate::domain::review::error::ReviewError;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct Review {
    pub id: i32,
    pub movie_id: Option<i32>,
    pub user_id: Option<i32>,
    pub rating: Option<i16>,
    pub review_text: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub review_date: Option<OffsetDateTime>,
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


impl Review {
    pub async fn get_all(app_state: State<AppState>) -> Result<Json<Vec<Review>>, ReviewError> {
        let reviews = sqlx::query_as!(
            Review,
            r#"
                SELECT *
                FROM reviews
                ORDER BY id DESC
            "#
        )
        .fetch_all(&app_state.pool)
        .await?;

        Ok(Json(reviews))
    }

    pub async fn get_by_id(Path(id): Path<i32>, app_state: State<AppState>) -> Result<Json<Review>, ReviewError> {
        let review = sqlx::query_as!(
            Review,
            r#"
                SELECT *
                FROM reviews
                WHERE id = $1
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => ReviewError::NotFound(id),
            _ => ReviewError::Database(err),
        })?;

        Ok(Json(review))
    }

    pub async fn get_by_movie(
        Path(movie_id): Path<i32>,
        app_state: State<AppState>,
    ) -> Result<Json<Vec<Review>>, ReviewError> {
        let reviews = sqlx::query_as!(
            Review,
            r#"
                SELECT *
                FROM reviews
                WHERE movie_id = $1
                ORDER BY review_date DESC
            "#,
            movie_id
        )
        .fetch_all(&app_state.pool)
        .await?;

        Ok(Json(reviews))
    }

    pub async fn create(
        app_state: State<AppState>,
        Json(body): Json<CreateReviewDto>,
    ) -> Result<(StatusCode, Json<Review>), ReviewError> {
        // Validate rating is between 1 and 10
        if let Some(rating) = body.rating {
            if !(1..=10).contains(&rating) {
                return Err(ReviewError::InvalidRating(rating));
            }
        }

        let review = sqlx::query_as!(
            Review,
            r#"
                INSERT INTO reviews (movie_id, user_id, rating, review_text)
                VALUES ($1, $2, $3, $4)
                RETURNING *
            "#,
            body.movie_id,
            body.user_id,
            body.rating,
            body.review_text
        )
        .fetch_one(&app_state.pool)
        .await?;

        Ok((StatusCode::CREATED, Json(review)))
    }

    pub async fn update(
        Path(id): Path<i32>,
        app_state: State<AppState>,
        Json(body): Json<UpdateReviewDto>,
    ) -> Result<Json<Review>, ReviewError> {
        // Validate rating if provided
        if let Some(rating) = body.rating {
            if !(1..=10).contains(&rating) {
                return Err(ReviewError::InvalidRating(rating));
            }
        }

        let review = sqlx::query_as!(
            Review,
            r#"
                UPDATE reviews
                SET rating = COALESCE($1, rating),
                    review_text = COALESCE($2, review_text)
                WHERE id = $3
                RETURNING *
            "#,
            body.rating,
            body.review_text,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => ReviewError::NotFound(id),
            _ => ReviewError::Database(err),
        })?;

        Ok(Json(review))
    }

    pub async fn delete(
        Path(id): Path<i32>,
        app_state: State<AppState>,
    ) -> Result<Json<DeleteReviewResult>, ReviewError> {
        let result = sqlx::query_as!(
            DeleteReviewResult,
            r#"
                DELETE FROM reviews
                WHERE id = $1
                RETURNING id
            "#,
            id
        )
        .fetch_one(&app_state.pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => ReviewError::NotFound(id),
            _ => ReviewError::Database(err),
        })?;

        Ok(Json(result))
    }
}
