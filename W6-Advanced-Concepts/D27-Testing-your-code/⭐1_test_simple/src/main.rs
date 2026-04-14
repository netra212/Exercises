fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("Cannot divide by zero".to_string());
    }
    Ok(a / b)
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("10 / 2 = {:?}", divide(10, 2));
    println!("10 / 0 = {:?}", divide(10, 0));
    println!("-10 / 2 = {:?}", divide(-10, 2));
    println!("\nRun `cargo test` to see the test results!");
}

/* ========================================================== */
/*                         🦀 TESTS 🦀                        */
/* ========================================================== */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_division() {
        let result = divide(10, 2);
        assert_eq!(result, Ok(5));
    }

    #[test]
    fn test_division_by_zero() {
        let result = divide(10, 0);
        assert!(result.is_err());
    }

    #[test]
    fn test_negative_numbers() {
        let result = divide(-10, 2);
        assert_eq!(result, Ok(-5));
    }
}
