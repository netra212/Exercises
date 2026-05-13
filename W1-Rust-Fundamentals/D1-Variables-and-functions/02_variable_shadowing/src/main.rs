#[cfg(test)]
mod setup;

// imports goes here.

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    // TODO: Create a variable called 'number' and assign it the value 5
    let number = 0;
    println!("The original number is: {number}");

    // TODO: Shadow 'number' by adding 1 to it
    let number = number + 0;
    println!("After shadowing, number is: {number}");

    // TODO: Shadow 'number' again by multiplying it by 2
    let number = number * 1;
    println!("After second shadowing, number is: {number}");
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// main (shadowing):
//   - Shadowing means re-declaring the same name with `let` in the same scope
//   - Look up: variable shadowing, let bindings
