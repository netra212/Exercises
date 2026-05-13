use thiserror::Error;

// Using thiserror - clean and simple
// Benefits:
// ✅ Automatic Display implementation via #[error(...)]
// ✅ Automatic Error trait implementation
// ✅ Clean, declarative error messages
#[derive(Error, Debug)]
enum OrderError {
    #[error("Product is out of stock")]
    OutOfStock,
    #[error("Invalid quantity requested")]
    InvalidQuantity,
    #[error("Payment processing failed")]
    PaymentFailed,
}

fn place_order(item: &str) -> Result<String, OrderError> {
    if item.contains("soldout") {
        return Err(OrderError::OutOfStock);
    }

    if item.contains("qty0") {
        return Err(OrderError::InvalidQuantity);
    }

    if item.contains("nopay") {
        return Err(OrderError::PaymentFailed);
    }

    Ok("Order placed!".to_string())
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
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
