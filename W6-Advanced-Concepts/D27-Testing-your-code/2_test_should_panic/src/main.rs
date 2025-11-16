#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO 1: Implement get_product_price function
// - Create a function that takes product_id: usize as parameter
// - Return f64 by accessing a vector at the given product_id
// - Create a vector with at least 3 prices: vec![49.99, 99.99, 149.99]
// - Access the vector using prices[product_id] syntax
// - The function will panic if product_id is out of bounds (this is expected!)
// Research: vector indexing, panic behavior
fn get_product_price(_product_id: usize) -> f64 {
    0.0
}

fn main() {
    println!("=== Product Catalog ===\n");
    println!("Product 0 price: ${:.2}", get_product_price(0));
    println!("Product 1 price: ${:.2}", get_product_price(1));
    println!("Product 2 price: ${:.2}", get_product_price(2));
    println!("\nRun `cargo test` to see the panic tests!");
}

/* ========================================================== */
/*                         🦀 TESTS 🦀                        */
/* ========================================================== */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_product_id() {
        let _result = get_product_price(1);
        // TODO: Once you implement get_product_price, uncomment the line below:
        // assert_eq!(result, 99.99);
    }

    // TODO 2: Write a test with #[should_panic] attribute
    // - Mark this test function with #[test] and #[should_panic]
    // - Call get_product_price() with a product_id that is out of bounds (e.g., 10)
    // - The test should PASS because the function panics as expected
    // - Remove the panic!() and implement the actual test
    // Research: #[should_panic] attribute, testing panic behavior
    #[test]
    #[should_panic]
    fn test_invalid_product_id() {
        panic!("TODO: Call get_product_price with out of bounds product_id");
    }

    // TODO 3: Use #[should_panic(expected = "...")] to verify panic message
    // - Mark this test function with #[test] and #[should_panic(expected = "...")]
    // - The expected string should be "index out of bounds" (part of the panic message)
    // - Call get_product_price() with a large out of bounds product_id (e.g., 100)
    // - The test should PASS if the panic message contains the expected text
    // - Remove the panic!() and implement the actual test
    // Research: #[should_panic(expected = "...")] attribute, panic messages
    #[test]
    #[should_panic(expected = "TODO")]
    fn test_panic_message() {
        panic!("TODO: Call get_product_price with out of bounds product_id");
    }
}
