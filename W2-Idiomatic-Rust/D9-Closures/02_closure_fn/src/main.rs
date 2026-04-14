#[cfg(test)]
mod setup;

fn repeat_message(message: &str, times: usize) -> Vec<String> {
    // TODO: Repeat the message `times` times and collect into a Vec
    vec![]
}

fn find_items_containing(items: &[String], search: &str) -> Vec<String> {
    // TODO: Return only items that contain the search string
    vec![]
}

fn create_formatter(prefix: &str) -> impl Fn(&str) -> String {
    // TODO: Return a closure that formats strings with the given prefix
    |text| format!("{}", text)
}

fn apply_multiple_times(value: i32, operation: impl Fn(i32) -> i32, times: usize) -> i32 {
    // TODO: Apply the operation closure `times` times and return the final value
    value
}

fn main() {
    println!("=== Fn Trait Closures ===");

    // Test your implementations
    let messages = repeat_message("Hello", 3);
    println!("Repeated messages: {:?}", messages);

    let items = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
    let filtered = find_items_containing(&items, "l");
    println!("Items containing 'l': {:?}", filtered);

    let formatter = create_formatter("INFO");
    println!("{}", formatter("System ready"));

    let result = apply_multiple_times(2, |x| x * 2, 3);
    println!("Applied 3 times: 2 -> {}", result);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// repeat_message:
//   - Use (0..times).map(|_| message.to_string()).collect()
//   - Look up: ranges, map(), collect(), Fn closure capture
//
// find_items_containing:
//   - Use items.iter().filter(|item| item.contains(search)).cloned().collect()
//   - Look up: filter(), contains(), cloned()
//
// create_formatter:
//   - Use move |text| format!("{}: {}", prefix, text) to capture prefix
//   - Look up: move closures, returning impl Fn
//
// apply_multiple_times:
//   - Use a loop or fold: (0..times).fold(value, |acc, _| operation(acc))
//   - Look up: fold(), Fn trait allows multiple calls
