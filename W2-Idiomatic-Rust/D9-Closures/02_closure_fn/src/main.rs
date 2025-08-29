#[cfg(test)]
mod setup;

fn repeat_message(message: &str, times: usize) -> Vec<String> {
    // TODO: Create a closure that captures message and use it to repeat the message
    // Research: Look up Fn trait and immutable borrowing in closures
    vec![]
}

fn find_items_containing(items: &[String], search: &str) -> Vec<String> {
    // TODO: Use a closure to filter items that contain the search string
    // Research: Look up iterator filter methods and closure predicates with Fn trait
    vec![]
}

fn create_formatter(prefix: &str) -> impl Fn(&str) -> String {
    // TODO: Return a closure that formats strings with the given prefix
    // Research: Look up returning closures and environment capture with Fn trait
    |text| format!("{}", text)
}

fn apply_multiple_times(value: i32, operation: impl Fn(i32) -> i32, times: usize) -> i32 {
    // TODO: Apply the same closure multiple times to transform the value
    // Research: Look up how Fn trait allows multiple calls to the same closure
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
