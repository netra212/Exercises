fn get_item(index: usize) -> i32 {
    let items = vec![10, 20, 30];
    items[index]  // Panics if index out of bounds
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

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
        let result = get_item(1);
        assert_eq!(result, 20);
    }

    #[test]
    #[should_panic]
    fn test_invalid_index() {
        get_item(10);  // This should panic
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn test_panic_message() {
        get_item(100);  // Panics with specific message
    }
}
