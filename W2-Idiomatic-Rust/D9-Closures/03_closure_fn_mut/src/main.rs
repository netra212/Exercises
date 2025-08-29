#[cfg(test)]
mod setup;

fn create_counter(start: i32) -> impl FnMut() -> i32 {
    // TODO: Create a closure that maintains and increments a counter
    // Research: Look up FnMut trait and mutable borrowing in closures
    || 0
}

fn accumulate_values(values: &[i32]) -> impl FnMut(i32) -> i32 {
    // TODO: Return a closure that accumulates values with running sum
    // Research: Look up mutable state in closures and FnMut trait
    |value| value
}

fn create_history_tracker() -> impl FnMut(String) -> Vec<String> {
    // TODO: Create a closure that tracks history of all added items
    // Research: Look up mutable collections in closures
    |item| vec![item]
}

fn main() {
    println!("=== FnMut Trait Closures ===");

    // Test your implementations
    let mut counter = create_counter(5);
    println!("Counter: {}, {}, {}", counter(), counter(), counter());

    let values = vec![1, 2, 3, 4, 5];
    let mut accumulator = accumulate_values(&values);
    println!("Accumulator: {}, {}, {}", accumulator(10), accumulator(20), accumulator(5));

    let mut tracker = create_history_tracker();
    println!("History: {:?}", tracker("first".to_string()));
    println!("History: {:?}", tracker("second".to_string()));
}
