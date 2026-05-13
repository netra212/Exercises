#[cfg(test)]
mod setup;

static mut COUNT: i32 = 0;

fn get_static_message() -> &'static str {
    // TODO: Return a string literal (string literals have 'static lifetime)
    ""
}

fn print_message(msg: &'static str) {
    // TODO: Print the message
}

fn increment_counter() -> i32 {
    // TODO: Safely increment the static COUNT variable and return its new value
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// get_static_message:
//   - Return this exact string literal: "I live for the entire program!"
//   - Look up: 'static lifetime, string literals, &'static str
//
// print_message:
//   - Just println!("{}", msg)
//   - Look up: 'static lifetime as parameter constraint
//
// increment_counter:
//   - Use: unsafe { COUNT += 1; COUNT }
//   - Look up: static mut, unsafe block, why mutation of globals requires unsafe
