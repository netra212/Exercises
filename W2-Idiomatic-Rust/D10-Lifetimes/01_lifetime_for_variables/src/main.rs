#[cfg(test)]
mod setup;

fn find_longest_word(words: Vec<&str>) -> &str {
    // TODO: Return a reference to the longest word in the vector
    // Research: How do lifetimes work with function parameters and return values?
    ""
}

fn get_max_value(numbers: &[i32]) -> &i32 {
    // TODO: Return a reference to the maximum value in the slice
    // Research: How to return references that live as long as the input?
    &0
}

fn safe_reference_access(data: Vec<String>) -> Option<String> {
    // TODO: Safely get the first element without creating dangling references
    // Research: How to avoid lifetime issues when working with owned data?
    None
}

fn main() {
    println!("=== Variable Lifetime Management ===");

    let words = vec!["hello", "rust", "programming", "world"];
    let longest = find_longest_word(words);
    println!("Longest word: {}", longest);

    let numbers = [10, 42, 7, 99, 15];
    let max_val = get_max_value(&numbers);
    println!("Max value: {}", max_val);

    let data = vec!["first".to_string(), "second".to_string()];
    let first = safe_reference_access(data);
    println!("First element: {:?}", first);
}
