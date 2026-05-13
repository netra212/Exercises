#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO: return Err for product_id 0 and 999, and Ok with an inventory string otherwise
async fn check_inventory(product_id: u32) -> Result<String, String> {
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// check_inventory:
//   - Use early if-return guards for the two invalid IDs before the Ok path
//   - Look up: async fn, Result, tokio::test for writing async tests
