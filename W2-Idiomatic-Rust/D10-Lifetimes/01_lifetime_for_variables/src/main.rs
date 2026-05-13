#[cfg(test)]
mod setup;

fn find_longest_word(words: Vec<&str>) -> &str {
    // TODO: Return a reference to the longest word in the vector
    ""
}

fn get_max_value(numbers: &[i32]) -> &i32 {
    // TODO: Return a reference to the maximum value in the slice
    &0
}

fn safe_reference_access(data: Vec<String>) -> Option<String> {
    // TODO: Return the first element as an owned String, or None if empty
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// find_longest_word:
//   - Use words.iter().max_by_key(|w| w.len()).copied().unwrap_or("")
//   - Look up: max_by_key(), iter(), lifetime of returned reference
//
// get_max_value:
//   - Use numbers.iter().max().unwrap_or(&0)
//   - Look up: max(), returning references from slices
//
// safe_reference_access:
//   - Use data.into_iter().next() — consumes the Vec, returns owned String
//   - Look up: into_iter(), Option, why we return String not &String
