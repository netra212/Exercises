use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateReviewDto {
    pub movie_id: Option<i32>,
    pub user_id: Option<i32>,
    pub rating: Option<i16>,
    pub review_text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateReviewDto {
    pub rating: Option<i16>,
    pub review_text: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DeleteReviewResult {
    pub id: i32,
}
