#[cfg(test)]
mod setup;

fn create_counter(start: i32) -> impl FnMut() -> i32 {
    // TODO: Return a closure that increments and returns a counter starting at `start`
    || 0
}

fn accumulate_values(values: &[i32]) -> impl FnMut(i32) -> i32 {
    // TODO: Return a closure that adds each new value to a running sum
    |value| value
}

fn create_history_tracker() -> impl FnMut(String) -> Vec<String> {
    // TODO: Return a closure that appends each item to a history and returns it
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// create_counter:
//   - Use move || { count += 1; count } — capture `count` mutably
//   - Look up: FnMut, move closures, mutable captured variables
//
// accumulate_values:
//   - Use move |value| { sum += value; sum } — capture `sum: i32` initialized to 0
//   - Look up: mutable state in closures, FnMut trait
//
// create_history_tracker:
//   - Use move |item: String| { history.push(item); history.clone() }
//   - Look up: Vec in closures, push(), clone()
