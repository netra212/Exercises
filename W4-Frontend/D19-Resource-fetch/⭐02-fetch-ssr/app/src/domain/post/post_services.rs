use leptos::prelude::*;
use serde::{Deserialize, Serialize};

const BASE_URL: &str = "https://jsonplaceholder.typicode.com/posts";
const LIMIT: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PostDto {
    pub id: i32,
    pub title: String,
    pub body: String,
    #[serde(rename = "userId")]
    pub user_id: i32,
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                         */
/* ========================================================== */

#[server(GetPosts)]
pub async fn get_posts() -> Result<Vec<PostDto>, ServerFnError> {
    let resp = match reqwest::get(format!("{BASE_URL}?_limit={LIMIT}")).await {
        Ok(response) => response,
        Err(err) => return Err(ServerFnError::ServerError(err.to_string())),
    };
    
    let posts = match resp.json::<Vec<PostDto>>().await {
        Ok(data) => data,
        Err(err) => return Err(ServerFnError::ServerError(err.to_string())),
    };
    
    Ok(posts)
}
