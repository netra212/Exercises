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

    // TODO: Implement scrape method
    // This should:
    // 1. Wait for rate limiter permission
    // 2. Use retry_with_backoff to fetch the URL with retries
    // 3. Return ScrapedData or error
    // Research: How to measure request duration, reqwest::Client::get()
    pub async fn scrape(&self, url: &str) -> Result<ScrapedData, Box<dyn std::error::Error + Send + Sync>> {
        // TODO: Wait for rate limiter

        // TODO: Measure start time

        // TODO: Use retry_with_backoff to fetch the URL
        // Hint: retry_with_backoff takes max_retries and a closure that returns Result
        // The closure should use self.client.get(url).send().await
        // Research: reqwest Response methods (.status(), .text())

        // Placeholder - implement this!
        Err("Not implemented".into())
    }

    // TODO: Implement scrape_concurrent method
    // This should scrape multiple URLs concurrently
    // Research: futures::future::join_all or tokio::spawn for concurrent tasks
    // Hint: You can use join_all with scrape() calls
    pub async fn scrape_concurrent(&self, urls: &[&str]) -> Vec<Result<ScrapedData, Box<dyn std::error::Error + Send + Sync>>> {
        // TODO: Implement concurrent scraping
        // 1. Create a vector of futures by mapping over urls
        // 2. Use futures::future::join_all or similar to await all futures
        // Research: How to collect async results

        // Placeholder - implement this! This is sequential, not concurrent!
        let mut results = Vec::new();
        for url in urls {
            results.push(self.scrape(url).await);
        }
        results
    }
}
