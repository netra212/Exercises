use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CreateBookDto {
    pub title: String,
    pub author: String,
    pub year: u16,
}

#[derive(Debug, Deserialize)]
pub struct UpdateBookDto {
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<u16>,
}

#[derive(Debug, Deserialize, Default)]
pub struct Pagination {
    pub offset: Option<usize>,
    pub limit: Option<usize>,
}
