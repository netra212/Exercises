fn validate_shipping(address: &str, zip: &str, weight: f64) -> Result<String, String> {
    // Check address - return immediately if invalid
    if address.len() < 5 {
        return Err("Address too short".to_string());
    }

    // Check zip code - return immediately if invalid
    if zip.len() != 5 || !zip.chars().all(|c| c.is_ascii_digit()) {
        return Err("Zip code must be 5 digits".to_string());
    }

    // Check weight - return immediately if invalid
    if weight <= 0.0 || weight > 50.0 {
        return Err("Weight must be between 0 and 50 kg".to_string());
    }

    // All checks passed
    Ok("Shipping is valid".to_string())
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("=== Shipping Validation (Early Return Pattern) ===\n");

    // Test with multiple problems - only first error is returned
    println!("Invalid address, zip, and weight:");
    println!("{:?}\n", validate_shipping("123", "abc", 100.0));

    // Test with one problem - invalid zip
    println!("Invalid zip code:");
    println!("{:?}\n", validate_shipping("123 Main Street", "abc", 10.0));

    // Test with one problem - weight too heavy
    println!("Weight too heavy:");
    println!("{:?}\n", validate_shipping("123 Main Street", "12345", 75.0));

    // Test with valid data
    println!("Valid shipping:");
    println!("{:?}", validate_shipping("123 Main Street", "12345", 10.5));
}
