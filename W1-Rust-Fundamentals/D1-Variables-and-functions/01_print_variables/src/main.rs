#[cfg(test)]
mod setup;

fn get_greeting() -> String {
    // TODO: Create a greeting message that says "Hello, Rust!"
    // Look up string literals and string conversion methods in Rust documentation
    let message = "Hello, World!";
    message.to_string()
}

fn main() {
    println!("{}", get_greeting());
}
