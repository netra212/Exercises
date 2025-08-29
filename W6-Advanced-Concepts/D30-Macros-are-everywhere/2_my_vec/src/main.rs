#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

macro_rules! my_vec {
    // TODO: Implement the my_vec! macro that creates a Vec from a comma-separated list
    // - Use the pattern $($element:expr),* to match any number of expressions
    // - Create a new Vec using Vec::new()
    // - Use $(...)* to repeat the push operation for each element
    // Research: macro_rules!, repetition patterns, expression fragments
    ($($element:expr),*) => {{
        let mut v = Vec::new();
        // TODO: Use $(...)* pattern to push each element
        v
    }};
}

fn main() {
    let numbers: Vec<i32> = my_vec![1, 2, 3, 4, 5];
    println!("{:?}", numbers); // [1, 2, 3, 4, 5]
}
