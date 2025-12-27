use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateMovieDto {
    pub title: String,
    pub release_year: Option<i16>,
    pub director: Option<String>,
    pub genre_id: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMovieDto {
    pub title: Option<String>,
    pub release_year: Option<i16>,
    pub director: Option<String>,
    pub genre_id: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct DeleteMovieResult {
    pub id: i32,
}

#[derive(Debug, Deserialize)]
pub struct AddActorDto {
    pub actor_id: i32,
}

#[derive(Debug, Serialize)]
pub struct MovieActorResult {
    pub movie_id: i32,
    pub actor_id: i32,
}
