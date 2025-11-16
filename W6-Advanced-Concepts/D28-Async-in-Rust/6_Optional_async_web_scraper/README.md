+++
title = "async_web_scraper"
description = "Advanced exercise for building a concurrent web scraper with rate limiting and retry logic"
+++

## Background & Objectives

Build a production-ready async web scraper that demonstrates advanced async patterns including concurrent HTTP requests, rate limiting, exponential backoff retry logic, and graceful cancellation. This exercise combines multiple async concepts to create a real-world application.

## Specs

Complete the TODOs across multiple modules to build a complete async web scraper:

### 1. **Rate Limiter** (`src/rate_limiter.rs`)

Implement a token bucket rate limiter using Tokio's `Semaphore`:
- Use `Semaphore::acquire().await` to get a permit
- Track the last refill time using `Mutex<Instant>`
- Refill permits when the period elapses
- Ensure thread-safe concurrent access

### 2. **Retry Logic** (`src/retry.rs`)

Implement exponential backoff retry mechanism:
- Retry failed operations up to `max_retries` times
- Calculate exponential backoff delay: `base_delay * 2^attempts`
- Use `tokio::time::sleep` for delays
- Return the last error if all retries are exhausted

### 3. **Scraper** (`src/scraper.rs`)

Complete the web scraping implementation:
- **`scrape()`**: Use rate limiter, retry logic, and measure request duration
- **`scrape_concurrent()`**: Scrape multiple URLs concurrently using `futures::future::join_all` or spawning tasks
- Handle errors gracefully and return `Result` types

### Run the Program

```bash
cargo run
```

You should see:
- Sequential scraping (slower, respects rate limiting)
- Concurrent scraping (faster, still respects rate limiting)
- Cancellation demonstration

### Test Your Solution

```bash
cargo test
```

## Key Concepts

- **Concurrent HTTP Requests**: Using `reqwest` async client
- **Rate Limiting**: Token bucket algorithm with `Semaphore`
- **Exponential Backoff**: Retry failed requests with increasing delays
- **Task Cancellation**: Gracefully abort long-running operations
- **Error Handling**: Propagating errors in async contexts
- **Concurrent Futures**: Using `join_all` or `spawn` for parallelism
- **Duration Measurement**: Tracking request performance

## Bonus Challenges

1. Add a progress bar showing scraping progress
2. Implement a cache to avoid re-scraping URLs
3. Add support for parsing HTML content
4. Implement connection pooling for better performance
5. Add metrics collection (success rate, avg response time)
6. Implement circuit breaker pattern for failing endpoints

## Resources

- [Tokio Semaphore docs](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html)
- [Reqwest async client](https://docs.rs/reqwest/latest/reqwest/)
- [Exponential backoff algorithm](https://en.wikipedia.org/wiki/Exponential_backoff)
- [Token bucket rate limiting](https://en.wikipedia.org/wiki/Token_bucket)
