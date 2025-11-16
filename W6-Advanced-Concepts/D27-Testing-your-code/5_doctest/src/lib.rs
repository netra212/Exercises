#[cfg(test)]
mod setup;

/// Formats a price amount as a currency string with dollar sign and two decimal places.
///
/// # Examples
///
/// TODO: Add a doctest example that tests formatting 49.99 as "$49.99"
/// Research: How to write code examples in doc comments using ```
/// ```
/// // Your test here
/// ```
///
/// TODO: Add a doctest example that tests formatting 1000.0 as "$1000.00"
/// Research: How to use assert_eq! in doctests
/// ```
/// // Your test here
/// ```
pub fn format_price(amount: f64) -> String {
    format!("${:.2}", amount)
}

/// Calculates the total price for a quantity of items.
///
/// # Examples
///
/// TODO: Add a doctest example that tests calculating 3 items at $49.99 each = Ok(149.97)
/// Research: How to test Result types in doctests
/// ```
/// // Your test here
/// ```
///
/// TODO: Add a doctest example that tests quantity 0 returns an error
/// Research: How to use assert! with .is_err() in doctests
/// ```
/// // Your test here
/// ```
pub fn calculate_total(price: f64, quantity: u32) -> Result<f64, String> {
    if quantity == 0 {
        return Err("Quantity must be greater than zero".to_string());
    }
    Ok(price * quantity as f64)
}
