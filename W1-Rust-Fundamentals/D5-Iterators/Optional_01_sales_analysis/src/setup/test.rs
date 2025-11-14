#[cfg(feature = "solution")]
#[path = "solution_transaction.rs"]
mod solution_transaction;

#[cfg(feature = "solution")]
#[path = "solution_analysis.rs"]
mod solution_analysis;

#[cfg(feature = "solution")]
use solution_transaction::Transaction;
#[cfg(feature = "solution")]
use solution_analysis::*;

#[cfg(not(feature = "solution"))]
use crate::transaction::Transaction;
#[cfg(not(feature = "solution"))]
use crate::analysis::*;

// Helper function to create test transactions
fn create_test_transactions() -> Vec<Transaction> {
    vec![
        Transaction::new("Laptop", "Electronics", 1200.0, "Alice"),
        Transaction::new("Mouse", "Electronics", 25.0, "Bob"),
        Transaction::new("Keyboard", "Electronics", 75.0, "Alice"),
        Transaction::new("Desk", "Furniture", 350.0, "Charlie"),
        Transaction::new("Chair", "Furniture", 200.0, "Alice"),
    ]
}

// === Transaction Struct Tests ===

#[test]
fn test_transaction_creation() {
    let t = Transaction::new("Laptop", "Electronics", 1200.0, "Alice");
    assert_eq!(t.get_product(), "Laptop");
    assert_eq!(t.get_category(), "Electronics");
    assert_eq!(t.get_amount(), 1200.0);
    assert_eq!(t.get_customer(), "Alice");
}

// === Basic Analysis Tests ===

#[test]
fn test_calculate_total_revenue() {
    let transactions = create_test_transactions();
    let total = calculate_total_revenue(&transactions);
    assert_eq!(total, 1850.0);
}

#[test]
fn test_filter_by_category() {
    let transactions = create_test_transactions();
    let electronics = filter_by_category(&transactions, "Electronics");
    assert_eq!(electronics.len(), 3);

    let furniture = filter_by_category(&transactions, "Furniture");
    assert_eq!(furniture.len(), 2);

    let nonexistent = filter_by_category(&transactions, "Books");
    assert_eq!(nonexistent.len(), 0);
}

#[test]
fn test_revenue_by_category() {
    let transactions = create_test_transactions();
    let electronics_revenue = revenue_by_category(&transactions, "Electronics");
    assert_eq!(electronics_revenue, 1300.0);

    let furniture_revenue = revenue_by_category(&transactions, "Furniture");
    assert_eq!(furniture_revenue, 550.0);

    let books_revenue = revenue_by_category(&transactions, "Books");
    assert_eq!(books_revenue, 0.0);
}

// === Advanced Analysis Tests ===

#[test]
fn test_top_products() {
    let transactions = create_test_transactions();
    let top_2 = top_products(&transactions, 2);

    assert_eq!(top_2.len(), 2);
    assert_eq!(top_2[0].0, "Laptop");
    assert_eq!(top_2[0].1, 1200.0);
    assert_eq!(top_2[1].0, "Desk");
    assert_eq!(top_2[1].1, 350.0);
}

#[test]
fn test_top_products_more_than_available() {
    let transactions = create_test_transactions();
    let top_10 = top_products(&transactions, 10);
    assert_eq!(top_10.len(), 5); // Only 5 products in test data
}

#[test]
fn test_average_transaction_amount() {
    let transactions = create_test_transactions();
    let avg = average_transaction_amount(&transactions);
    assert_eq!(avg, 370.0); // 1850.0 / 5
}

#[test]
fn test_high_value_customers() {
    let transactions = create_test_transactions();
    let high_value = high_value_customers(&transactions, 500.0);

    // Alice spent 1200 + 75 + 200 = 1475
    // Charlie spent 350
    // Bob spent 25
    assert_eq!(high_value.len(), 1);
    assert!(high_value.contains(&"Alice".to_string()));
}

#[test]
fn test_high_value_customers_low_threshold() {
    let transactions = create_test_transactions();
    let customers = high_value_customers(&transactions, 20.0);
    assert_eq!(customers.len(), 3); // All customers
}

// === Data Aggregation Tests ===

#[test]
fn test_count_by_category() {
    let transactions = create_test_transactions();
    let counts = count_by_category(&transactions);

    assert_eq!(counts.get("Electronics"), Some(&3));
    assert_eq!(counts.get("Furniture"), Some(&2));
    assert_eq!(counts.len(), 2);
}

#[test]
fn test_get_unique_products() {
    let mut transactions = create_test_transactions();
    // Add duplicate
    transactions.push(Transaction::new("Laptop", "Electronics", 1200.0, "Bob"));

    let unique = get_unique_products(&transactions);
    assert_eq!(unique.len(), 5); // 5 unique products despite 6 transactions
    assert!(unique.contains(&"Laptop".to_string()));
    assert!(unique.contains(&"Mouse".to_string()));
    assert!(unique.contains(&"Keyboard".to_string()));
    assert!(unique.contains(&"Desk".to_string()));
    assert!(unique.contains(&"Chair".to_string()));
}

#[test]
fn test_filter_by_amount_range() {
    let transactions = create_test_transactions();
    let mid_range = filter_by_amount_range(&transactions, 50.0, 300.0);

    // Should include: Mouse (25) - NO, Keyboard (75) - YES, Desk (350) - NO, Chair (200) - YES
    assert_eq!(mid_range.len(), 2);
}

#[test]
fn test_filter_by_amount_range_inclusive() {
    let transactions = create_test_transactions();
    let exact_match = filter_by_amount_range(&transactions, 200.0, 200.0);
    assert_eq!(exact_match.len(), 1); // Chair at exactly 200.0
}

#[test]
fn test_revenue_per_customer() {
    let transactions = create_test_transactions();
    let customer_revenue = revenue_per_customer(&transactions);

    assert_eq!(customer_revenue.get("Alice"), Some(&1475.0)); // 1200 + 75 + 200
    assert_eq!(customer_revenue.get("Bob"), Some(&25.0));
    assert_eq!(customer_revenue.get("Charlie"), Some(&350.0));
    assert_eq!(customer_revenue.len(), 3);
}

// === Source Code Pattern Tests ===

#[test]
fn test_transaction_has_all_fields() {
    let source_code = get_transaction_source();
    assert!(source_code.contains("pub product: String") || source_code.contains("pub product : String"));
    assert!(source_code.contains("pub category: String") || source_code.contains("pub category : String"));
    assert!(source_code.contains("pub amount: f64") || source_code.contains("pub amount : f64"));
    assert!(source_code.contains("pub customer: String") || source_code.contains("pub customer : String"));
}

fn get_transaction_source() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution_transaction.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../transaction.rs")
    }
}
