/// Adds two numbers together.
///
/// # Examples
///
/// ```
/// # use D27_Testing_your_code::add;
/// let result = add(2, 3);
/// assert_eq!(result, 5);
/// ```
///
/// ```
/// # use D27_Testing_your_code::add;
/// let result = add(0, 0);
/// assert_eq!(result, 0);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Divides two numbers.
///
/// # Examples
///
/// ```
/// # use D27_Testing_your_code::divide;
/// let result = divide(10, 2);
/// assert_eq!(result, Ok(5));
/// ```
///
/// ```
/// # use D27_Testing_your_code::divide;
/// let result = divide(10, 0);
/// assert!(result.is_err());
/// ```
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("Cannot divide by zero".to_string());
    }
    Ok(a / b)
}
