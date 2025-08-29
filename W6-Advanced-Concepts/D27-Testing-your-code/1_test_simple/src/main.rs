#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn divide(_a: i32, _b: i32) -> Result<i32, String> {
    // TODO: Implement the divide function that returns Result<i32, String>
    // Research: Result type, error handling in Rust
    Ok(0)
}

fn main() {
    println!("10 / 2 = {:?}", divide(10, 2));
    println!("10 / 0 = {:?}", divide(10, 0));
    println!("-10 / 2 = {:?}", divide(-10, 2));
    println!("\nRun `cargo test` to see the test results!");
}

/* ========================================================== */
/*                    TODO: Your Implementation               */
/* ========================================================== */

// TODO 1: Implement the divide function signature
// - Takes two i32 parameters (a and b)
// - Returns Result<i32, String>

// TODO 2: Add error handling for division by zero
// - Check if b is 0
// - Return Err("Cannot divide by zero".to_string()) if b is 0
// Research: if statements, return early pattern

// TODO 3: Implement successful division
// - Perform the division (a / b)
// - Return Ok(result)
// Research: Ok() and Err() constructors
