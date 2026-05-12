#[cfg(test)]
mod setup;

/// Formats a price amount as a currency string with dollar sign and two decimal places.
///
/// # Examples
///
/// TODO: add a doctest that asserts format_price(49.99) == "$49.99"
/// ```
/// // Your test here
/// ```
///
/// TODO: add a doctest that asserts format_price(1000.0) == "$1000.00"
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
/// TODO: add a doctest that asserts calculate_total(49.99, 3) == Ok(149.97)
/// ```
/// // Your test here
/// ```
///
/// TODO: add a doctest that asserts calculate_total(49.99, 0) returns an Err
/// ```
/// // Your test here
/// ```
pub fn calculate_total(price: f64, quantity: u32) -> Result<f64, String> {
    if quantity == 0 {
        return Err("Quantity must be greater than zero".to_string());
    }
    Ok(price * quantity as f64)
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Doctests:
//   - Code inside ``` blocks in doc comments is compiled and run as tests
//   - You need to import or use the full path to call the function inside a doctest
//   - Look up: doc-test, assert_eq!, assert!(result.is_err())
