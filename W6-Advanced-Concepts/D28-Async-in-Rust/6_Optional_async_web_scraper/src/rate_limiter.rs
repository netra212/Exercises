use std::time::Duration;
use tokio::time::{sleep, Instant};
use tokio::sync::Semaphore;

pub struct RateLimiter {
    semaphore: Semaphore,
    rate_per_period: usize,
    period: Duration,
    last_refill: tokio::sync::Mutex<Instant>,
}

impl RateLimiter {
    pub fn new(rate_per_period: usize, period: Duration) -> Self {
        Self {
            semaphore: Semaphore::new(rate_per_period),
            rate_per_period,
            period,
            last_refill: tokio::sync::Mutex::new(Instant::now()),
        }
    }

    // TODO: Implement acquire method
    // This should implement a token bucket rate limiter
    // 1. Acquire a permit from the semaphore
    // 2. Check if we need to refill based on elapsed time
    // 3. If period has elapsed, refill the semaphore
    // Research: Semaphore::acquire(), add_permits(), how token bucket works
    pub async fn acquire(&self) {
        // TODO: Implement rate limiting logic
        // Hint: Use self.semaphore.acquire().await
        // Then check if period has elapsed and refill if needed

        // TODO: Add refill logic here
        // 1. Lock last_refill
        // 2. Check if period has elapsed
        // 3. If yes, add permits back to semaphore and update last_refill

        // Placeholder - implement this!
        sleep(Duration::from_millis(100)).await;
    }
}
