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

    // TODO: acquire a semaphore permit, then refill if the period has elapsed
    pub async fn acquire(&self) {
        sleep(Duration::from_millis(100)).await; // placeholder
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// acquire:
//   - First call self.semaphore.acquire().await (forget the permit — it just blocks)
//   - Then lock last_refill, check elapsed against self.period, and add_permits if needed
//   - Look up: Semaphore::acquire, Semaphore::add_permits, tokio::sync::Mutex
