use leptos::prelude::*;
use serde::{Deserialize, Serialize};

const BASE_URL: &str = "https://jsonplaceholder.typicode.com/posts";
const LIMIT: usize = 5;

// TODO: Add PartialEq and Eq to derives to enable equality comparison
#[derive(Debug, Clone, Hash, Serialize, Deserialize)]
pub struct PostDto {
    pub id: i32,
    // TODO: Add title field of type String
    // TODO: Add body field of type String
    // TODO: Add user_id field of type i32 with #[serde(rename = "userId")] attribute
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                         */
/* ========================================================== */

#[server(GetPosts)]
pub async fn get_posts() -> Result<Vec<PostDto>, ServerFnError> {
    // TODO: Implement the get_posts server function
    // Hint: Make a reqwest::get to BASE_URL with _limit query parameter
    // Hint: Parse the response as JSON Vec<PostDto>
    // Hint: Return Ok(posts) on success or Err(ServerFnError::ServerError) on error

    Ok(vec![])
}
