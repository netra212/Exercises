#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO 1: Implement vec_without_capacity function
// - Create a function that takes n: usize as parameter
// - Return a Vec<i32> containing numbers from 0 to n-1
// - Use Vec::new() to create the vector (without pre-allocation)
// - Use a loop to push each number (0..n) as i32 into the vector
// Research: Vec::new(), push(), loops in Rust
pub fn vec_without_capacity(_n: usize) -> Vec<i32> {
    Vec::new()
}

// TODO 2: Implement vec_with_capacity function
// - Create a function that takes n: usize as parameter
// - Return a Vec<i32> containing numbers from 0 to n-1
// - Use Vec::with_capacity(n) to pre-allocate space for n elements
// - Use a loop to push each number (0..n) as i32 into the vector
// Research: Vec::with_capacity(), performance benefits of pre-allocation
pub fn vec_with_capacity(_n: usize) -> Vec<i32> {
    Vec::new()
}
