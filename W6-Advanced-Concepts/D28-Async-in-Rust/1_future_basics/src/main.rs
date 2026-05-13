#[cfg(test)]
mod setup;

use std::future::Future;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO: print a message and return 42 synchronously
fn regular_function() -> i32 {
    0
}

// TODO: print a message and return 42 — note the async keyword
async fn async_function() -> i32 {
    0
}

// TODO: demonstrate Future laziness — create the future, then .await it separately
#[tokio::main]
async fn main() {
    println!("=== Future Basics Demo ===");
    // Add your implementation here
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// async_function / Future laziness:
//   - Calling an async fn without .await only creates a Future — it doesn't execute yet
//   - Look up: async fn, Future trait, .await keyword
//
// main:
//   - Store the future in a variable first, print that it was created, then .await it
//   - Look up: #[tokio::main], async main
