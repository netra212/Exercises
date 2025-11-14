// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

use super::solution_transaction::Transaction;
use super::solution_analysis::*;

/* ========================================================== */
/*                      🦀 MAIN 🦀                            */
/* ========================================================== */

pub fn main() {
    // Sample sales data
    let transactions = vec![
        Transaction::new("Laptop", "Electronics", 1200.0, "Alice"),
        Transaction::new("Mouse", "Electronics", 25.0, "Bob"),
        Transaction::new("Keyboard", "Electronics", 75.0, "Alice"),
        Transaction::new("Desk", "Furniture", 350.0, "Charlie"),
        Transaction::new("Chair", "Furniture", 200.0, "Alice"),
        Transaction::new("Monitor", "Electronics", 300.0, "Bob"),
        Transaction::new("Lamp", "Furniture", 45.0, "Charlie"),
        Transaction::new("Headphones", "Electronics", 150.0, "Alice"),
        Transaction::new("Webcam", "Electronics", 80.0, "Bob"),
        Transaction::new("Bookshelf", "Furniture", 180.0, "Charlie"),
    ];

    println!("=== Sales Data Analysis ===\n");

    // Total revenue
    let total = calculate_total_revenue(&transactions);
    println!("Total Revenue: ${:.2}", total);

    // Revenue by category
    let electronics_revenue = revenue_by_category(&transactions, "Electronics");
    let furniture_revenue = revenue_by_category(&transactions, "Furniture");
    println!("\nRevenue by Category:");
    println!("  Electronics: ${:.2}", electronics_revenue);
    println!("  Furniture: ${:.2}", furniture_revenue);

    // Top 3 products
    let top_3 = top_products(&transactions, 3);
    println!("\nTop 3 Products by Revenue:");
    for (i, (product, revenue)) in top_3.iter().enumerate() {
        println!("  {}. {} - ${:.2}", i + 1, product, revenue);
    }

    // Average transaction
    let avg = average_transaction_amount(&transactions);
    println!("\nAverage Transaction Amount: ${:.2}", avg);

    // High value customers (>$500)
    let vip_customers = high_value_customers(&transactions, 500.0);
    println!("\nHigh Value Customers (>$500): {:?}", vip_customers);

    // Transactions per category
    let category_counts = count_by_category(&transactions);
    println!("\nTransactions per Category: {:?}", category_counts);

    // Unique products
    let unique = get_unique_products(&transactions);
    println!("\nUnique Products ({}): {:?}", unique.len(), unique);

    // Transactions in range $50-$200
    let mid_range = filter_by_amount_range(&transactions, 50.0, 200.0);
    println!("\nTransactions between $50-$200 ({}):", mid_range.len());
    for t in mid_range {
        println!("  {} - ${:.2}", t.get_product(), t.get_amount());
    }

    // Revenue per customer
    let customer_revenue = revenue_per_customer(&transactions);
    println!("\nRevenue per Customer:");
    for (customer, revenue) in customer_revenue {
        println!("  {}: ${:.2}", customer, revenue);
    }
}
