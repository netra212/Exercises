#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO: Implement an async function called `fetch_data` that:
// - Takes a u32 parameter called `id`
// - Returns Result<String, String>
// - Returns Err("Invalid ID") if id == 0
// - Returns Err("Not found") if id == 999
// - Returns Ok(format!("Data for ID {}", id)) otherwise
// Research: How to declare async functions and use Result types
async fn fetch_data(id: u32) -> Result<String, String> {
    // TODO: Add validation for id == 0, return appropriate error

    // TODO: Add validation for id == 999, return appropriate error

    // TODO: Return success case with formatted string
    Ok(format!("Data for ID {}", id))
}

#[tokio::main]
async fn main() {
    println!("Fetch ID 1: {:?}", fetch_data(1).await);
    println!("Fetch ID 0: {:?}", fetch_data(0).await);
    println!("Fetch ID 999: {:?}", fetch_data(999).await);
    println!("\nRun `cargo test` to see the async test results!");
}
