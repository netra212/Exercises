#[cfg(test)]
mod setup;

use std::fmt;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[derive(Debug)]
enum OrderError {
    // TODO: Define three variants: OutOfStock, InvalidQuantity, PaymentFailed
    // Research: Enum variant syntax in Rust
    OutOfStock,
    InvalidQuantity,
    PaymentFailed,
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: Implement Display trait to return user-friendly error messages
        // Research: Pattern matching in Display implementations
        match self {
            OrderError::OutOfStock => write!(f, "Error"),
            OrderError::InvalidQuantity => write!(f, "Error"),
            OrderError::PaymentFailed => write!(f, "Error"),
        }
    }
}

fn place_order(_item: &str) -> Result<String, OrderError> {
    // TODO: Implement place_order function that returns Result<String, OrderError>
    // - Return Err(OrderError::OutOfStock) if item contains "soldout"
    // - Return Err(OrderError::InvalidQuantity) if item contains "qty0"
    // - Return Err(OrderError::PaymentFailed) if item contains "nopay"
    // - Return Ok("Order placed!".to_string()) for valid orders
    // Research: String methods (contains), Result type
    Ok(String::new())
}

fn main() {
    println!("=== Order Processing ===");

    // Test your implementations
    match place_order("laptop") {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }

    match place_order("phone-soldout") {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }

    match place_order("tablet-qty0") {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }

    match place_order("monitor-nopay") {
        Ok(msg) => println!("✓ {}", msg),
        Err(err) => println!("✗ {}", err),
    }
}
