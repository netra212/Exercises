// * 🧪 RUSTFLAGS="--cfg solution_exists" cargo test --features solution

// TODO 1: Implement apply_operation function
// This function should:
//   - Take two numbers (a: i32, b: i32)
//   - Take an operation closure that takes two i32 parameters and returns i32
//   - Call the operation with a and b, and return the result
// Look up closure syntax and function parameters in Rust documentation
pub fn apply_operation(a: i32, b: i32, operation: impl Fn(i32, i32) -> i32) -> i32 {
    operation(a, b)
}

// TODO 2: Implement apply_to_each function
// This function should:
//   - Take a vector of numbers (numbers: Vec<i32>)
//   - Take a transform closure that takes one i32 and returns i32
//   - Apply the transform to each number and return a new Vec<i32>
// Look up iterator methods (map, collect) in Rust documentation
pub fn apply_to_each(numbers: Vec<i32>, transform: impl Fn(i32) -> i32) -> Vec<i32> {
    numbers.iter().map(|&n| transform(n)).collect()
}

// TODO 3: Implement filter_numbers function
// This function should:
//   - Take a vector of numbers (numbers: Vec<i32>)
//   - Take a predicate closure that takes &i32 and returns bool
//   - Return only numbers where the predicate returns true
// Look up iterator filter method in Rust documentation
pub fn filter_numbers(numbers: Vec<i32>, predicate: impl Fn(&i32) -> bool) -> Vec<i32> {
    numbers.into_iter().filter(|n| predicate(n)).collect()
}
