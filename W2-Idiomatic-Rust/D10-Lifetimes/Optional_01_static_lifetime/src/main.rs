#[cfg(test)]
mod setup;

static mut COUNT: i32 = 0;

fn get_static_message() -> &'static str {
    // TODO: Return a string literal with 'static lifetime
    // Research: What is a 'static lifetime and when is it used?
    ""
}

fn print_message(msg: &'static str) {
    // TODO: Print the message that has a 'static lifetime
    // Research: How do 'static lifetimes work with function parameters?
}

fn increment_counter() -> i32 {
    // TODO: Safely increment and return the COUNT static variable
    // Research: Why do we need unsafe to modify static mut variables?
    0
}

fn main() {
    println!("=== Static Lifetime and Static Variables ===");

    // Test static lifetime
    let message = get_static_message();
    print_message(message);

    println!("Program continues running...");

    // Test static variable modification
    let count1 = increment_counter();
    println!("Count is now: {}", count1);

    let count2 = increment_counter();
    println!("Count is now: {}", count2);
}
