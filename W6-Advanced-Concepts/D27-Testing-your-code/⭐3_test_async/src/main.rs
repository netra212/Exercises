// Async function that can fail
async fn fetch_data(id: u32) -> Result<String, String> {
    if id == 0 {
        return Err("Invalid ID".to_string());
    }

    if id == 999 {
        return Err("Not found".to_string());
    }

    Ok(format!("Data for ID {}", id))
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[tokio::main]
async fn main() {
    println!("Fetch ID 1: {:?}", fetch_data(1).await);
    println!("Fetch ID 0: {:?}", fetch_data(0).await);
    println!("Fetch ID 999: {:?}", fetch_data(999).await);
    println!("\nRun `cargo test` to see the async test results!");
}

/* ========================================================== */
/*                         🦀 TESTS 🦀                        */
/* ========================================================== */

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fetch_success() {
        let result = fetch_data(1).await;
        assert_eq!(result, Ok("Data for ID 1".to_string()));
    }

    #[tokio::test]
    async fn test_fetch_invalid_id() {
        let result = fetch_data(0).await;
        assert!(result.is_err());
        assert_eq!(result, Err("Invalid ID".to_string()));
    }

    #[tokio::test]
    async fn test_fetch_not_found() {
        let result = fetch_data(999).await;
        assert_eq!(result, Err("Not found".to_string()));
    }
}
