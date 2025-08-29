#[cfg(test)]
mod setup;

use std::collections::HashMap;

macro_rules! hashmap {
    // TODO: Define the macro pattern to accept key-value pairs with => separators
    // Research: How to use $() for macro patterns and * for repetition
    // Hint: The pattern should look like: $($key:expr => $value:expr),*
    ($($key:expr => $value:expr),*) => {{
        let mut map = HashMap::new();
        // TODO: Implement the macro body to insert key-value pairs into the HashMap
        // Research: How to use repetition $(...)* to repeat code for each pair
        // Hint: Use map.insert($key, $value) inside the repetition
        $(let _ = ($key, $value);)*  // This line should be replaced with actual insert calls
        map
    }};
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    let scores: HashMap<&str, i32> = hashmap! {
        "Alice" => 100,
        "Bob" => 85,
        "Carol" => 92
    };
    println!("{:?}", scores);
}
