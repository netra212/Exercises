#[tokio::test]
async fn test_check_inventory_success() {
    let source_code = get_source_code();
    let has_check_inventory = source_code.contains("async fn check_inventory");
    assert!(has_check_inventory, "check_inventory async function should be implemented");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::check_inventory;
        let result = check_inventory(1).await;
        assert_eq!(result, Ok("Product 1 in stock: 50 units".to_string()));
    }
}

#[tokio::test]
async fn test_check_inventory_invalid_id() {
    let source_code = get_source_code();
    let has_product_id_zero_check = source_code.contains("product_id == 0") || source_code.contains("if product_id == 0");
    assert!(has_product_id_zero_check, "Should check for product_id == 0 and return an error");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::check_inventory;
        let result = check_inventory(0).await;
        assert!(result.is_err(), "Should return error for invalid product ID (0)");
        assert_eq!(result, Err("Invalid product ID".to_string()));
    }
}

#[tokio::test]
async fn test_check_inventory_not_found() {
    let source_code = get_source_code();
    let has_not_found_check = source_code.contains("product_id == 999") || source_code.contains("if product_id == 999");
    assert!(has_not_found_check, "Should check for product_id == 999 and return a not found error");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::check_inventory;
        let result = check_inventory(999).await;
        assert_eq!(result, Err("Product not found".to_string()));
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
