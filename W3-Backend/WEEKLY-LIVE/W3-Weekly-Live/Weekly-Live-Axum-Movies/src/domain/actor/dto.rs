use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateActorDto {
    pub name: String,
    pub birth_year: Option<i16>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateActorDto {
    pub name: Option<String>,
    pub birth_year: Option<i16>,
}

#[derive(Debug, Serialize)]
pub struct DeleteActorResult {
    pub id: i32,
}
