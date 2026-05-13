#[cfg(test)]
mod setup;

fn apply_to_numbers(numbers: Vec<i32>, operation: impl Fn(i32) -> i32) -> Vec<i32> {
    // TODO: Apply the closure to each number and return new vector
    vec![]
}

fn count_matching(items: &[String], predicate: impl Fn(&String) -> bool) -> usize {
    // TODO: Count how many items match the predicate closure
    0
}

fn create_greeting_closure(greeting: String) -> impl Fn(&str) -> String {
    // TODO: Return a closure that captures the greeting and formats it with a name
    |name| format!("Hello, {}!", name)
}

fn main() {
    println!("=== Closure Basics Exercises ===");

    // Test your implementations
    let numbers = vec![1, 2, 3, 4, 5];
    let doubled = apply_to_numbers(numbers, |x| x * 2);
    println!("Doubled numbers: {:?}", doubled);

    let words = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
    let long_count = count_matching(&words, |s| s.len() > 4);
    println!("Words longer than 4 chars: {}", long_count);

    let greet = create_greeting_closure("Welcome".to_string());
    println!("{}", greet("Rustacean"));
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// apply_to_numbers:
//   - Use numbers.into_iter().map(operation).collect()
//   - Look up: iter() vs into_iter(), map(), collect()
//
// count_matching:
//   - Use items.iter().filter(|item| predicate(item)).count()
//   - Look up: filter(), count(), closure predicates
//
// create_greeting_closure:
//   - Use move |name| format!("{}, {}!", greeting, name) to capture greeting by value
//   - Look up: move closures, capturing by value
