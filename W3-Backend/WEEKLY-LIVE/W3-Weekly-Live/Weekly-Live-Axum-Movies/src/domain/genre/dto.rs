use serde::{Deserialize, Serialize};

use crate::domain::genre::genre::GenreName;

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateGenreDto {
    pub name: GenreName,
}

#[derive(Debug, Deserialize)]
pub struct UpdateGenreDto {
    pub name: Option<GenreName>,
}

#[derive(Debug, Serialize)]
pub struct DeleteGenreResult {
    pub id: i32,
}
