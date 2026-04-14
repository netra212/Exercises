use D27_Testing_your_code::{add, divide};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("5 + 3 = {}", add(5, 3));
    println!("10 / 2 = {:?}", divide(10, 2));
    println!("10 / 0 = {:?}", divide(10, 0));
    println!("\nRun `cargo test` to run doctests!");
}
