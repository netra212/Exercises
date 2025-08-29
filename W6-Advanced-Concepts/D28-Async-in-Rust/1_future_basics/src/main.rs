#[cfg(test)]
mod setup;

use std::future::Future;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO: Implement a regular synchronous function that returns i32
// - Should print "Regular function executing NOW"
// - Should return 42
// Research: Regular function syntax, println! macro
fn regular_function() -> i32 {
    0  // Replace with your implementation
}

// TODO: Implement an async function that returns a Future<Output = i32>
// - Should use the async keyword
// - Should print "Async function executing NOW"
// - Should return 42
// Research: async fn syntax, Future trait
async fn async_function() -> i32 {
    0  // Replace with your implementation
}

// TODO: Create an async main function that demonstrates Future laziness
// - Use #[tokio::main] attribute
// - Call regular_function() and print its result
// - Create a Future by calling async_function() (without .await)
// - Print a message showing the Future was created but hasn't executed
// - Use .await to execute the Future and print its result
// Research: tokio runtime, .await keyword, Future execution
#[tokio::main]
async fn main() {
    println!("=== Future Basics Demo ===");
    // Add your implementation here
}
