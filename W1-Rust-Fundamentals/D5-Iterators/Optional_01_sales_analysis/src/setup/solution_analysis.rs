// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

use super::solution_transaction::Transaction;
use std::collections::{HashMap, HashSet};

/* ========================================================== */
/*                   ✨ ANALYSIS FUNCTIONS ✨                 */
/* ========================================================== */

// TODO: Calculate total revenue from all transactions
// Use iterator methods: iter() and sum()
// Look up sum() method in Rust iterator documentation
pub fn calculate_total_revenue(transactions: &[Transaction]) -> f64 {
    transactions.iter().map(|t| t.get_amount()).sum()
}

// TODO: Find all transactions for a specific category
// Use iterator methods: filter() and collect()
// Look up filter() method in Rust iterator documentation
pub fn filter_by_category<'a>(
    transactions: &'a [Transaction],
    category: &str,
) -> Vec<&'a Transaction> {
    transactions
        .iter()
        .filter(|t| t.get_category() == category)
        .collect()
}

// TODO: Calculate total revenue by category
// Use iterator methods: filter(), map(), and sum()
// This requires chaining multiple iterator methods together
pub fn revenue_by_category(transactions: &[Transaction], category: &str) -> f64 {
    transactions
        .iter()
        .filter(|t| t.get_category() == category)
        .map(|t| t.get_amount())
        .sum()
}

// TODO: Find the top N products by revenue
// Steps:
// 1. Create a HashMap to accumulate revenue per product
// 2. Use fold() to populate the HashMap
// 3. Convert to Vec and sort by revenue (descending)
// 4. Take top N products
// Look up fold(), sort_by(), and take() in Rust documentation
pub fn top_products(transactions: &[Transaction], n: usize) -> Vec<(String, f64)> {
    let product_revenue = transactions.iter().fold(HashMap::new(), |mut acc, t| {
        *acc.entry(t.get_product().to_string())
            .or_insert(0.0) += t.get_amount();
        acc
    });

    let mut products: Vec<(String, f64)> = product_revenue.into_iter().collect();
    products.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    products.into_iter().take(n).collect()
}

// TODO: Calculate average transaction amount
// Use iterator methods: map() to get amounts, then sum and count
// Look up iterator methods for calculating averages
pub fn average_transaction_amount(transactions: &[Transaction]) -> f64 {
    if transactions.is_empty() {
        return 0.0;
    }
    let total: f64 = transactions.iter().map(|t| t.get_amount()).sum();
    total / transactions.len() as f64
}

// TODO: Find all customers who spent more than a threshold
// Use iterator methods: fold() to accumulate spending per customer
// Then filter() the HashMap to find customers above threshold
// Look up HashMap and iterator methods
pub fn high_value_customers(transactions: &[Transaction], threshold: f64) -> Vec<String> {
    let customer_spending = transactions.iter().fold(HashMap::new(), |mut acc, t| {
        *acc.entry(t.get_customer().to_string())
            .or_insert(0.0) += t.get_amount();
        acc
    });

    customer_spending
        .into_iter()
        .filter(|(_, total)| *total > threshold)
        .map(|(customer, _)| customer)
        .collect()
}

// TODO: Count transactions per category
// Use fold() to create a HashMap<String, usize> counting transactions
// Look up HashMap entry API and fold()
pub fn count_by_category(transactions: &[Transaction]) -> HashMap<String, usize> {
    transactions.iter().fold(HashMap::new(), |mut acc, t| {
        *acc.entry(t.get_category().to_string()).or_insert(0) += 1;
        acc
    })
}

// TODO: Get unique product names
// Use iterator methods: map() to get product names
// Then collect into a HashSet for uniqueness, then back to Vec
// Look up HashSet in Rust documentation
pub fn get_unique_products(transactions: &[Transaction]) -> Vec<String> {
    transactions
        .iter()
        .map(|t| t.get_product().to_string())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect()
}

// TODO: Find transactions in a specific amount range
// Use filter() with multiple conditions (amount >= min && amount <= max)
// Look up filter() with complex predicates
pub fn filter_by_amount_range<'a>(
    transactions: &'a [Transaction],
    min_amount: f64,
    max_amount: f64,
) -> Vec<&'a Transaction> {
    transactions
        .iter()
        .filter(|t| t.get_amount() >= min_amount && t.get_amount() <= max_amount)
        .collect()
}

// TODO: Calculate total revenue per customer
// Use fold() to create HashMap<String, f64> accumulating spending
// Look up HashMap entry API with or_insert()
pub fn revenue_per_customer(transactions: &[Transaction]) -> HashMap<String, f64> {
    transactions.iter().fold(HashMap::new(), |mut acc, t| {
        *acc.entry(t.get_customer().to_string())
            .or_insert(0.0) += t.get_amount();
        acc
    })
}
