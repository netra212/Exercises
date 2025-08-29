#[cfg(test)]
mod setup;

/// Adds two numbers together.
///
/// # Examples
///
/// TODO: Add a doctest example that tests adding 2 + 3 = 5
/// Research: How to write code examples in doc comments using ```
/// ```
/// // Your test here
/// ```
///
/// TODO: Add a doctest example that tests adding 0 + 0 = 0
/// Research: How to use assert_eq! in doctests
/// ```
/// // Your test here
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Divides two numbers.
///
/// # Examples
///
/// TODO: Add a doctest example that tests successful division (10 / 2 = Ok(5))
/// Research: How to test Result types in doctests
/// ```
/// // Your test here
/// ```
///
/// TODO: Add a doctest example that tests division by zero returns error
/// Research: How to use assert! with .is_err() in doctests
/// ```
/// // Your test here
/// ```
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("Cannot divide by zero".to_string());
    }
    Ok(a / b)
}
