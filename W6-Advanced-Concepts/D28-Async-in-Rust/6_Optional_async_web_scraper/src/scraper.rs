use crate::rate_limiter::RateLimiter;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ScrapedData {
    pub url: String,
    pub content: String,
    pub status_code: u16,
    pub duration: Duration,
}

pub struct Scraper {
    rate_limiter: RateLimiter,
    max_retries: u32,
    client: reqwest::Client,
}

impl Scraper {
    pub fn new(rate_limiter: RateLimiter, max_retries: u32) -> Self {
        Self {
            rate_limiter,
            max_retries,
            client: reqwest::Client::new(),
        }
    }

    // TODO: acquire rate limiter, measure time, use retry_with_backoff to fetch, return ScrapedData
    pub async fn scrape(&self, url: &str) -> Result<ScrapedData, Box<dyn std::error::Error + Send + Sync>> {
        Err("Not implemented".into())
    }

    // TODO: scrape all URLs concurrently (not sequentially) and collect the results
    pub async fn scrape_concurrent(&self, urls: &[&str]) -> Vec<Result<ScrapedData, Box<dyn std::error::Error + Send + Sync>>> {
        let mut results = Vec::new();
        for url in urls {
            results.push(self.scrape(url).await);
        }
        results
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// scrape:
//   - Call self.rate_limiter.acquire().await before the request
//   - Use std::time::Instant to measure duration around the retry block
//   - Look up: reqwest::Response::status, reqwest::Response::text, retry_with_backoff
//
// scrape_concurrent:
//   - Map urls to futures, then drive all of them at once
//   - Look up: futures::future::join_all, or tokio::spawn with Arc<Self>
