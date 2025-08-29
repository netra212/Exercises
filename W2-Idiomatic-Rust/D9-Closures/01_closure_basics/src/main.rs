#[cfg(test)]
mod setup;

fn apply_to_numbers(numbers: Vec<i32>, operation: impl Fn(i32) -> i32) -> Vec<i32> {
    // TODO: Apply the closure to each number and return new vector
    // Research: Look up iterator methods and closure parameters in Rust
    vec![]
}

fn count_matching(items: &[String], predicate: impl Fn(&String) -> bool) -> usize {
    // TODO: Count how many items match the predicate closure
    // Research: Look up iterator filter methods and closure predicates
    0
}

fn create_greeting_closure(greeting: String) -> impl Fn(&str) -> String {
    // TODO: Return a closure that captures the greeting and formats it with a name
    // Research: Look up closure environment capture and move keyword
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
