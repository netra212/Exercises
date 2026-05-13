#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn validate_price(_price: f64) -> Result<f64, String> {
    // TODO: return Err for prices <= 0 or > 10000, and Ok(price) for valid ones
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// validate_price:
//   - Use early returns with Err(...) for each invalid condition
//   - Look up: Result, f64 comparison operators, early return pattern
