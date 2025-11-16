use thiserror::Error;

// Using thiserror for clean, declarative error messages
// Benefits:
// ✅ Automatic Display implementation via #[error(...)]
// ✅ Automatic Error trait implementation
// ✅ Supports error variants with data
#[derive(Error, Debug)]
enum ProductError {
    #[error("Product '{0}' is out of stock")]
    OutOfStock(String),
    #[error("Product '{0}' is too expensive: ${1:.2}")]
    TooExpensive(String, f64),
}

fn validate_product(name: &str, price: f64) -> Result<String, ProductError> {
    if name.is_empty() {
        return Err(ProductError::OutOfStock(name.to_string()));
    }

    if price > 5000.0 {
        return Err(ProductError::TooExpensive(name.to_string(), price));
    }

    Ok(format!("Product '{}' is available at ${:.2}", name, price))
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("=== Product Validation ===\n");

    match validate_product("", 100.0) {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }

    match validate_product("Luxury Watch", 8999.99) {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }

    match validate_product("Laptop", 1499.99) {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }
}
