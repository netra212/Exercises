#[cfg(test)]
mod setup;

fn get_greeting() -> String {
    // TODO: Return a greeting string that says "Hello, Rust!"
    let message = "Hello, World!";
    message.to_string()
}

fn main() {
    println!("{}", get_greeting());
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// get_greeting:
//   - A string literal can be converted to a String with a method
//   - Look up: to_string, String::from
