use leptos::prelude::*;
use leptos::server_fn::codec::{GetUrl, Json};
use serde::{Deserialize, Serialize};

#[cfg(feature = "ssr")]
const BASE_URL: &str = "https://jsonplaceholder.typicode.com/posts";
#[cfg(feature = "ssr")]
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

/// * We need to specify input & output for mobile targets (Android, iOS) to work. DO NOT CHANGE.
#[server(GetPosts, "/api", input = GetUrl, output = Json)]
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
