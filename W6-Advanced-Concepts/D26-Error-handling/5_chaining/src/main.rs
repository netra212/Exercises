fn parse_code(s: &str) -> Result<String, String> {
    if s.is_empty() {
        return Err("Coupon code cannot be empty".to_string());
    }
    Ok(s.to_uppercase())
}

fn validate_code(code: String) -> Result<f64, String> {
    match code.as_str() {
        "SAVE10" => Ok(10.0),
        "SAVE20" => Ok(20.0),
        "SAVE50" => Ok(50.0),
        _ => Err("Invalid coupon code".to_string()),
    }
}

fn apply_discount(discount_percent: f64, price: f64) -> f64 {
    price - (price * discount_percent / 100.0)
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("=== Coupon Validation Chain ===\n");

    let original_price = 100.0;

    // and_then: chain parse → validate if success
    println!("Valid coupon 'SAVE20':");
    let result1 = parse_code("save20")
        .and_then(validate_code)
        .map(|discount| apply_discount(discount, original_price));
    println!("Original: ${:.2}, Final: ${:?}\n", original_price, result1);

    // Chain with invalid code - stops at validation
    println!("Invalid coupon 'INVALID':");
    let result2 = parse_code("invalid")
        .and_then(validate_code)
        .map(|discount| apply_discount(discount, original_price));
    println!("Result: {:?}\n", result2);

    // or_else: fallback if error - use 0% discount
    println!("Invalid coupon with fallback (0% discount):");
    let result3 = parse_code("xyz")
        .and_then(validate_code)
        .or_else(|_| Ok::<f64, String>(0.0))
        .map(|discount| apply_discount(discount, original_price));
    println!("Original: ${:.2}, Final: ${:?}\n", original_price, result3);

    // Empty code - fails at parsing
    println!("Empty coupon code:");
    let result4 = parse_code("")
        .and_then(validate_code)
        .or_else(|_| Ok::<f64, String>(0.0))
        .map(|discount| apply_discount(discount, original_price));
    println!("Original: ${:.2}, Final: ${:?}", original_price, result4);
}
