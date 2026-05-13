use validator::Validate;

// Using validator crate for struct validation
// Benefits:
// ✅ Declarative validation with derive macros
// ✅ Built-in validators (length, range, etc.)
// ✅ Detailed error messages per field
#[derive(Debug, Validate)]
struct ShippingAddress {
    #[validate(length(min = 5, max = 200))]
    street: String,

    #[validate(length(equal = 5))]
    zip_code: String,

    #[validate(length(min = 2, max = 50))]
    city: String,
}

fn create_address(
    street: &str,
    zip_code: &str,
    city: &str,
) -> Result<ShippingAddress, validator::ValidationErrors> {
    let address = ShippingAddress {
        street: street.to_string(),
        zip_code: zip_code.to_string(),
        city: city.to_string(),
    };

    address.validate()?;
    Ok(address)
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("=== Shipping Address Validation ===\n");

    println!("=== VALID ADDRESS ===");
    match create_address("123 Main Street", "12345", "New York") {
        Ok(address) => println!("✓ Address created: {}, {}", address.street, address.city),
        Err(err) => println!("✗ Validation failed:\n{}", err),
    }

    println!("\n=== INVALID STREET (too short) ===");
    match create_address("123", "12345", "Boston") {
        Ok(address) => println!("✓ Address created: {}", address.street),
        Err(err) => println!("✗ Validation failed:\n{}", err),
    }

    println!("\n=== INVALID ZIP CODE (not 5 digits) ===");
    match create_address("456 Oak Avenue", "123", "Chicago") {
        Ok(address) => println!("✓ Address created: {}", address.street),
        Err(err) => println!("✗ Validation failed:\n{}", err),
    }

    println!("\n=== INVALID CITY (too short) ===");
    match create_address("789 Pine Road", "54321", "L") {
        Ok(address) => println!("✓ Address created: {}", address.street),
        Err(err) => println!("✗ Validation failed:\n{}", err),
    }

    println!("\n=== MULTIPLE ERRORS ===");
    match create_address("St", "1", "A") {
        Ok(address) => println!("✓ Address created: {}", address.street),
        Err(err) => println!("✗ Validation failed:\n{}", err),
    }
}
