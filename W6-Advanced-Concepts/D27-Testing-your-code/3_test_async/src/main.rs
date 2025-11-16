#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO: Implement an async function called `check_inventory` that:
// - Takes a u32 parameter called `product_id`
// - Returns Result<String, String>
// - Returns Err("Invalid product ID") if product_id == 0
// - Returns Err("Product not found") if product_id == 999
// - Returns Ok(format!("Product {} in stock: 50 units", product_id)) otherwise
// Research: How to declare async functions and use Result types
async fn check_inventory(product_id: u32) -> Result<String, String> {
    // TODO: Add validation for product_id == 0, return appropriate error

    // TODO: Add validation for product_id == 999, return appropriate error

    // TODO: Return success case with formatted string showing inventory
    Ok(format!("Product {} in stock: 50 units", product_id))
}

#[tokio::main]
async fn main() {
    println!("=== Inventory Check ===\n");
    println!("Product 1: {:?}", check_inventory(1).await);
    println!("Product 0: {:?}", check_inventory(0).await);
    println!("Product 999: {:?}", check_inventory(999).await);
    println!("\nRun `cargo test` to see the async test results!");
}
