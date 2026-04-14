use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;

// TODO: retry an async operation up to max_retries times with exponential backoff delay
pub async fn retry_with_backoff<F, Fut, T, E>(
    max_retries: u32,
    mut operation: F,
) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    let mut attempts = 0;

    loop {
        match operation().await {
            Ok(result) => return Ok(result),
            Err(err) => {
                attempts += 1;

                if attempts >= max_retries {
                    return Err(err);
                }

                // TODO: compute delay as base_delay * 2^attempts (exponential backoff)
                let delay = Duration::from_millis(100);

                println!("Retry attempt {} after {:?}", attempts, delay);
                sleep(delay).await;
            }
        }
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// retry_with_backoff:
//   - Exponential delay formula: base_ms * 2u64.pow(attempts)
//   - Look up: u64::pow, Duration::from_millis, tokio::time::sleep

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[tokio::test]
    async fn test_retry_success_first_try() {
        let call_count = Arc::new(Mutex::new(0));
        let count_clone = call_count.clone();

        let result = retry_with_backoff(3, || {
            let count = count_clone.clone();
            async move {
                *count.lock().unwrap() += 1;
                Ok::<i32, String>(42)
            }
        }).await;

        assert_eq!(result, Ok(42));
        assert_eq!(*call_count.lock().unwrap(), 1);
    }

    #[tokio::test]
    async fn test_retry_success_after_failures() {
        let call_count = Arc::new(Mutex::new(0));
        let count_clone = call_count.clone();

        let result = retry_with_backoff(3, || {
            let count = count_clone.clone();
            async move {
                let mut c = count.lock().unwrap();
                *c += 1;
                let current = *c;
                drop(c);
                if current < 3 {
                    Err("Failed".to_string())
                } else {
                    Ok(42)
                }
            }
        }).await;

        assert_eq!(result, Ok(42));
        assert_eq!(*call_count.lock().unwrap(), 3);
    }

    #[tokio::test]
    async fn test_retry_exhausted() {
        let call_count = Arc::new(Mutex::new(0));
        let count_clone = call_count.clone();

        let result = retry_with_backoff(3, || {
            let count = count_clone.clone();
            async move {
                *count.lock().unwrap() += 1;
                Err::<i32, String>("Always fails".to_string())
            }
        }).await;

        assert!(result.is_err());
        assert_eq!(*call_count.lock().unwrap(), 3);
    }
}
