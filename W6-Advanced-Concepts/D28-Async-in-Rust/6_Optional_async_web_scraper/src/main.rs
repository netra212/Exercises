#[cfg(test)]
mod setup;

mod scraper;
mod rate_limiter;
mod retry;

use std::time::Duration;
use scraper::Scraper;
use rate_limiter::RateLimiter;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[tokio::main]
async fn main() {
    println!("=== Async Web Scraper ===\n");

    // Get URLs from CLI arguments or use defaults
    let args: Vec<String> = std::env::args().skip(1).collect();

    let urls: Vec<String> = if args.is_empty() {
        println!("Using default URLs (pass URLs as arguments to test custom ones)");
        println!("Example: cargo run https://example.com https://httpbin.org/get\n");
        vec![
            "https://httpbin.org/delay/1".to_string(),
            "https://httpbin.org/delay/1".to_string(),
            "https://httpbin.org/delay/1".to_string(),
            "https://httpbin.org/delay/2".to_string(),
            "https://httpbin.org/status/500".to_string(), // Will fail and retry
        ]
    } else {
        println!("Using {} custom URL(s)\n", args.len());
        args
    };

    let url_refs: Vec<&str> = urls.iter().map(|s| s.as_str()).collect();

    // Create scraper with rate limiting (2 requests per second)
    let rate_limiter = RateLimiter::new(2, Duration::from_secs(1));
    let scraper = Scraper::new(rate_limiter, 3); // 3 max retries

    println!("=== Sequential Scraping ===");
    let start = std::time::Instant::now();

    for url in &url_refs {
        match scraper.scrape(url).await {
            Ok(data) => println!("✓ Scraped {}: {} bytes", url, data.content.len()),
            Err(err) => println!("✗ Failed to scrape {}: {}", url, err),
        }
    }

    println!("Sequential time: {:?}\n", start.elapsed());

    println!("=== Concurrent Scraping ===");
    let start = std::time::Instant::now();

    let results = scraper.scrape_concurrent(&url_refs).await;

    for (url, result) in url_refs.iter().zip(results.iter()) {
        match result {
            Ok(data) => println!("✓ Scraped {}: {} bytes", url, data.content.len()),
            Err(err) => println!("✗ Failed to scrape {}: {}", url, err),
        }
    }

    println!("Concurrent time: {:?}\n", start.elapsed());

    println!("=== With Cancellation ===");
    let start = std::time::Instant::now();

    // Clone URLs for the spawned task (needs 'static lifetime)
    let urls_for_task: Vec<String> = urls.clone();

    // Spawn concurrent scraping as a task
    let task = tokio::spawn(async move {
        let url_refs_for_task: Vec<&str> = urls_for_task.iter().map(|s| s.as_str()).collect();
        scraper.scrape_concurrent(&url_refs_for_task).await
    });

    // Cancel after 3 seconds
    tokio::time::sleep(Duration::from_secs(3)).await;
    task.abort();

    match task.await {
        Ok(results) => {
            println!("✓ Completed {} requests", results.len());
        }
        Err(err) if err.is_cancelled() => {
            println!("✗ Scraping cancelled after {:?}", start.elapsed());
        }
        Err(err) => {
            println!("✗ Task failed: {}", err);
        }
    }
}
