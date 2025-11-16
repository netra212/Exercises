#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn validate_price(_price: f64) -> Result<f64, String> {
    // TODO: Implement the validate_price function that returns Result<f64, String>
    // Research: Result type, error handling in Rust
    Ok(0.0)
}

fn main() {
    println!("=== Product Price Validation ===\n");
    println!("Valid price ($49.99): {:?}", validate_price(49.99));
    println!("Zero price ($0.00): {:?}", validate_price(0.0));
    println!("Negative price (-$10.00): {:?}", validate_price(-10.0));
    println!("Expensive price ($15000.00): {:?}", validate_price(15000.0));
    println!("\nRun `cargo test` to see the test results!");
}

/* ========================================================== */
/*                    TODO: Your Implementation               */
/* ========================================================== */

// TODO 1: Implement the validate_price function signature
// - Takes one f64 parameter (price)
// - Returns Result<f64, String>

// TODO 2: Add validation for invalid prices
// - Check if price <= 0.0
// - Return Err("Price must be greater than zero".to_string()) if invalid
// Research: if statements, return early pattern, f64 comparison

// TODO 3: Add validation for unrealistic prices
// - Check if price > 10000.0
// - Return Err("Price cannot exceed $10,000".to_string()) if too high
// Research: multiple validation checks

// TODO 4: Implement successful validation
// - Return Ok(price) for valid prices (0.0 < price <= 10000.0)
// Research: Ok() and Err() constructors
