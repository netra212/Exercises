#[cfg(test)]
mod setup;

use std::collections::HashMap;

macro_rules! env_vars {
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
    let env: HashMap<&str, &str> = env_vars! {
        "DEBUG" => "true",
        "PORT" => "8080",
        "HOST" => "localhost"
    };
    println!("{:?}", env);
}
