#[cfg(test)]
mod setup;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

// TODO 1: Implement get_item function
// - Create a function that takes index: usize as parameter
// - Return i32 by accessing a vector at the given index
// - Create a vector with at least 3 elements: vec![10, 20, 30]
// - Access the vector using items[index] syntax
// - The function will panic if index is out of bounds (this is expected!)
// Research: vector indexing, panic behavior
fn get_item(_index: usize) -> i32 {
    0
}

fn main() {
    println!("Valid index (1): {}", get_item(1));
    println!("Valid index (0): {}", get_item(0));
    println!("Valid index (2): {}", get_item(2));
    println!("\nRun `cargo test` to see the panic tests!");
}

/* ========================================================== */
/*                         🦀 TESTS 🦀                        */
/* ========================================================== */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_index() {
        let _result = get_item(1);
        // TODO: Once you implement get_item, uncomment the line below:
        // assert_eq!(result, 20);
    }

    // TODO 2: Write a test with #[should_panic] attribute
    // - Mark this test function with #[test] and #[should_panic]
    // - Call get_item() with an index that is out of bounds (e.g., 10)
    // - The test should PASS because the function panics as expected
    // - Remove the panic!() and implement the actual test
    // Research: #[should_panic] attribute, testing panic behavior
    #[test]
    #[should_panic]
    fn test_invalid_index() {
        panic!("TODO: Call get_item with out of bounds index");
    }

    // TODO 3: Use #[should_panic(expected = "...")] to verify panic message
    // - Mark this test function with #[test] and #[should_panic(expected = "...")]
    // - The expected string should be "index out of bounds" (part of the panic message)
    // - Call get_item() with a large out of bounds index (e.g., 100)
    // - The test should PASS if the panic message contains the expected text
    // - Remove the panic!() and implement the actual test
    // Research: #[should_panic(expected = "...")] attribute, panic messages
    #[test]
    #[should_panic(expected = "TODO")]
    fn test_panic_message() {
        panic!("TODO: Call get_item with out of bounds index");
    }
}
