use leptos::prelude::*;

use crate::domain::cat::my_cat::{MyCat, CatCount, CatError};

const BASE_URL: &str = "https://api.thecatapi.com/v1/images/search";
const TIMER_DELAY_MS: u32 = 1000;


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                         */
/* ========================================================== */

pub async fn fetch_cats(count: CatCount) -> Result<Vec<String>, Error> {
    if count > 0 {
        gloo_timers::future::TimeoutFuture::new(TIMER_DELAY_MS).await;

        // make the request
        let res = reqwasm::http::Request::get(&format!(
            "{BASE_URL}?limit={count}",
        ))
        .send()
        .await?
        // convert it to JSON
        .json::<Vec<MyCat>>()
        .await?
        // TODO: Extract the URL field for each cat and return Vec<String>
        // Hint: Use into_iter(), take(count), map to extract cat.url, and collect()
        .into_iter()
        .take(count)
        .map(|_cat| String::new())
        .collect::<Vec<_>>();
        Ok(res)
    } else {
        Err(CatError::NonZeroCats)?
    }
}
