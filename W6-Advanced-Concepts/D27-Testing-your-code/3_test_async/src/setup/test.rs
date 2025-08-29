#[tokio::test]
async fn test_fetch_success() {
    let source_code = get_source_code();
    let has_fetch_data = source_code.contains("async fn fetch_data");
    assert!(has_fetch_data, "fetch_data async function should be implemented");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::fetch_data;
        let result = fetch_data(1).await;
        assert_eq!(result, Ok("Data for ID 1".to_string()));
    }
}

#[tokio::test]
async fn test_fetch_invalid_id() {
    let source_code = get_source_code();
    let has_id_zero_check = source_code.contains("id == 0") || source_code.contains("if id == 0");
    assert!(has_id_zero_check, "Should check for id == 0 and return an error");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::fetch_data;
        let result = fetch_data(0).await;
        assert!(result.is_err(), "Should return error for invalid ID (0)");
        assert_eq!(result, Err("Invalid ID".to_string()));
    }
}

#[tokio::test]
async fn test_fetch_not_found() {
    let source_code = get_source_code();
    let has_not_found_check = source_code.contains("id == 999") || source_code.contains("if id == 999");
    assert!(has_not_found_check, "Should check for id == 999 and return a not found error");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::fetch_data;
        let result = fetch_data(999).await;
        assert_eq!(result, Err("Not found".to_string()));
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../main.rs")
    }
}
