#[test]
fn test_rate_limiter_exists() {
    let source_code = get_rate_limiter_code();
    // Check for actual implementation, not just comments
    let has_acquire = source_code.contains("_permit = self.semaphore.acquire().await")
        || source_code.contains("let permit = self.semaphore.acquire().await");
    let has_refill = source_code.contains("self.semaphore.add_permits(");
    assert!(has_acquire && has_refill, "Code should implement rate limiting with semaphore acquire and refill");
}

#[test]
fn test_retry_logic_exists() {
    let source_code = get_retry_code();
    // Check for actual exponential backoff formula, not comments
    let has_exponential = source_code.contains("100 * 2_u64.pow(attempts")
        || source_code.contains("* 2_u64.pow(");
    assert!(has_exponential, "Code should implement exponential backoff with 2^attempts");
}

#[test]
fn test_concurrent_scraping() {
    let source_code = get_scraper_code();
    // Check for actual concurrent implementation
    let has_futures_collect = source_code.contains("map(|url| self.scrape(url)).collect()")
        || source_code.contains("map(|url| self.scrape(*url)).collect()");
    let has_join = source_code.contains("join_all(futures)") || source_code.contains("join_all(tasks)");
    assert!(has_futures_collect && has_join, "Code should implement concurrent scraping with join_all");
}

#[test]
fn test_async_http_client() {
    let source_code = get_scraper_code();
    // Check for actual retry usage with HTTP client
    let has_retry_call = source_code.contains("retry_with_backoff(self.max_retries,")
        || source_code.contains("retry_with_backoff(max_retries,");
    let has_http_get = source_code.contains("client.get(") && source_code.contains(".send().await");
    assert!(has_retry_call && has_http_get, "Code should use retry_with_backoff with HTTP client");
}

fn get_scraper_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../scraper.rs")
    }
}

fn get_rate_limiter_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../rate_limiter.rs")
    }
}

fn get_retry_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../retry.rs")
    }
}
