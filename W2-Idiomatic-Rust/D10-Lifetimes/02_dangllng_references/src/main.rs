#[cfg(test)]
mod setup;

fn extract_safe_data(input: Vec<String>) -> Vec<String> {
    // TODO: Return owned clones of the strings, not references to them
    vec![]
}

fn safe_string_operations(base: String, suffix: String) -> String {
    // TODO: Combine base and suffix into a new owned String
    String::new()
}

fn get_persistent_reference(data: &[i32]) -> Option<i32> {
    // TODO: Return the first element as an owned i32, not a reference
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// extract_safe_data:
//   - Use input.into_iter().collect() — you already own the Strings, just return them
//   - Or use input (the Vec is already owned)
//   - Look up: ownership, Vec, why references to dropped data cause errors
//
// safe_string_operations:
//   - Use base + &suffix or format!("{}{}", base, suffix)
//   - Look up: String concatenation, + operator, format!
//
// get_persistent_reference:
//   - Use data.first().copied() — copy the i32 value instead of returning a reference
//   - Look up: copied(), cloned(), returning owned values vs references
