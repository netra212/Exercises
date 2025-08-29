#[cfg(test)]
mod setup;

fn extract_safe_data(input: Vec<String>) -> Vec<String> {
    // TODO: Extract data safely without creating dangling references
    // Research: How to avoid borrowing data that will be dropped?
    vec![]
}

fn safe_string_operations(base: String, suffix: String) -> String {
    // TODO: Combine strings safely without creating references to dropped data
    // Research: How to work with owned data to avoid dangling references?
    String::new()
}

fn get_persistent_reference(data: &[i32]) -> Option<i32> {
    // TODO: Get a value that won't create dangling references when original data is dropped
    // Research: How to return owned data instead of borrowed data?
    None
}

fn main() {
    println!("=== Avoiding Dangling References ===");

    let input_data = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
    let safe_data = extract_safe_data(input_data);
    println!("Safe data: {:?}", safe_data);

    let base = "Hello".to_string();
    let suffix = " World!".to_string();
    let combined = safe_string_operations(base, suffix);
    println!("Combined: {}", combined);

    let numbers = [1, 2, 3, 4, 5];
    let persistent_val = get_persistent_reference(&numbers);
    println!("Persistent value: {:?}", persistent_val);
}
