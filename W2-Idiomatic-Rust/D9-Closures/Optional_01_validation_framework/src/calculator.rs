// TODO: Implement apply_operation — call the operation closure with a and b
pub fn apply_operation(a: i32, b: i32, operation: impl Fn(i32, i32) -> i32) -> i32 {
    0
}

// TODO: Implement apply_to_each — transform each number using the closure
pub fn apply_to_each(numbers: Vec<i32>, transform: impl Fn(i32) -> i32) -> Vec<i32> {
    vec![]
}

// TODO: Implement filter_numbers — keep only numbers where predicate returns true
pub fn filter_numbers(numbers: Vec<i32>, predicate: impl Fn(&i32) -> bool) -> Vec<i32> {
    vec![]
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// apply_operation:
//   - Just call: operation(a, b)
//   - Look up: calling closures, impl Fn parameters
//
// apply_to_each:
//   - Use: numbers.into_iter().map(transform).collect()
//   - Look up: map(), collect(), into_iter()
//
// filter_numbers:
//   - Use: numbers.into_iter().filter(|n| predicate(n)).collect()
//   - Look up: filter(), predicate closures, &i32 vs i32
