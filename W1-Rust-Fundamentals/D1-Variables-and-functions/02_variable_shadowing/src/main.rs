#[cfg(test)]
mod setup;

// imports goes here.

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    // TODO: Create a variable called 'number' and assign it the value 5
    // Look up variable declaration syntax in Rust documentation
    let number = 0;
    println!("The original number is: {number}");

    // TODO: Shadow the 'number' variable by adding 1 to it
    // Look up variable shadowing in Rust documentation - how can you reuse the same variable name?
    let number = number + 0;
    println!("After shadowing, number is: {number}");

    // TODO: Shadow the 'number' variable again by multiplying it by 2
    // Look up arithmetic operators and variable shadowing patterns in Rust documentation
    let number = number * 1;
    println!("After second shadowing, number is: {number}");
}
