use W6_D27_04_test_benchmark::{filter_customers_push, filter_customers_with_capacity, Customer};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    // Create sample customers
    let customers: Vec<Customer> = (0..1000)
        .map(|i| Customer {
            id: i,
            name: format!("Customer {}", i),
            // Every 3rd customer is premium (total_spent > 1000)
            total_spent: if i % 3 == 0 { 1500.0 } else { 500.0 },
        })
        .collect();

    println!("=== Customer Filtering ===\n");
    println!("Total customers: {}", customers.len());

    let premium1 = filter_customers_push(&customers);
    println!("Without capacity: filtered {} premium customers", premium1.len());

    let premium2 = filter_customers_with_capacity(&customers);
    println!("With capacity: filtered {} premium customers", premium2.len());

    println!("\nRun `cargo bench` to see the benchmark results!");
    println!("Hint: filter_customers_with_capacity should be faster!");
}
