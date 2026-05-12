#[cfg(test)]
mod setup;

use std::collections::HashMap;

macro_rules! env_vars {
    // TODO: insert each $key => $value pair into a HashMap using $(map.insert($key, $value);)*
    ($($key:expr => $value:expr),*) => {{
        let mut map = HashMap::new();
        $(let _ = ($key, $value);)*  // TODO: replace with actual map.insert calls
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// env_vars! macro:
//   - The => inside a macro pattern is a literal token, not an operator
//   - Replace the placeholder line with $(map.insert($key, $value);)*
//   - Look up: macro_rules! repetition, HashMap::insert
