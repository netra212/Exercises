use std::future::Future;

// Regular function - executes immediately
fn regular_function() -> i32 {
    println!("Regular function executing NOW");
    42
}

// Async function - returns a Future (lazy, doesn't execute yet)
async fn async_function() -> i32 {
    println!("Async function executing NOW");
    42
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

#[tokio::main]
async fn main() {
    println!("=== Regular Function ===");
    let result = regular_function();  // Executes immediately
    println!("Result: {}\n", result);

    println!("=== Async Function (Future) ===");
    let future = async_function();  // Does NOT execute yet! Just creates a Future
    println!("Future created, but async_function hasn't run yet!");

    println!("Now calling .await...");
    let result = future.await;  // NOW it executes
    println!("Result: {}", result);
}
