#[cfg(test)]
mod setup;

use std::fmt;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[derive(Debug)]
enum OrderError {
    OutOfStock,
    InvalidQuantity,
    PaymentFailed,
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: return a user-friendly message for each variant
        match self {
            OrderError::OutOfStock => write!(f, "Error"),
            OrderError::InvalidQuantity => write!(f, "Error"),
            OrderError::PaymentFailed => write!(f, "Error"),
        }
    }
}

fn place_order(_item: &str) -> Result<String, OrderError> {
    // TODO: return the appropriate OrderError variant based on the item string, or Ok
    Ok(String::new())
}

fn main() {
    println!("=== Order Processing ===");
    // (run the tests to verify your implementations)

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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// fmt::Display for OrderError:
//   - Each match arm should write a descriptive string, not "Error"
//   - Look up: fmt::Display, write! macro
//
// place_order:
//   - Think about str::contains to detect the keyword in the item name
//   - Look up: Result, early return with Err(...)
