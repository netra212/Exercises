// Demo of the working solution - for testing purposes only!
// Run with: cargo run --example solution_demo --features solution -- <urls>

#[path = "../src/setup/solution.rs"]
mod solution;

// Re-export main from solution
fn main() {
    solution::main()
}
