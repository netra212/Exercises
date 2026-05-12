#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO: index into a vec of prices and return the value — it should panic on out-of-bounds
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
        // TODO: once implemented, assert_eq!(result, 99.99)
    }

    // TODO: write a test that passes because get_product_price panics on an out-of-bounds id
    #[test]
    #[should_panic]
    fn test_invalid_product_id() {
        panic!("TODO: Call get_product_price with out of bounds product_id");
    }

    // TODO: write a test that verifies the panic message contains "index out of bounds"
    #[test]
    #[should_panic(expected = "TODO")]
    fn test_panic_message() {
        panic!("TODO: Call get_product_price with out of bounds product_id");
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// get_product_price:
//   - Direct vec indexing (vec[i]) panics automatically when out of bounds — no extra code needed
//   - Look up: Vec, vector indexing
//
// test_invalid_product_id / test_panic_message:
//   - Replace the placeholder panic! with a real call to get_product_price with a large index
//   - Look up: #[should_panic], #[should_panic(expected = "...")]
