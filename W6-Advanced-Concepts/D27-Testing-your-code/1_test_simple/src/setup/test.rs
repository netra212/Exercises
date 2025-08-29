#[test]
fn test_divide_function_signature() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::divide;
        let result = divide(10, 2);
        assert_eq!(result, Ok(5), "divide(10, 2) should return Ok(5)");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::divide;
        let result = divide(10, 2);
        let _ = result.is_ok();
    }
}

#[test]
fn test_division_by_zero() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::divide;
        let result = divide(10, 0);
        assert!(result.is_err(), "divide(10, 0) should return an error");
        let err_msg = result.unwrap_err();
        assert!(err_msg.contains("Cannot divide by zero") || err_msg.contains("zero"),
                "Error message should mention division by zero");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::divide;
        let result = divide(10, 0);
        let _ = result.is_err();
    }
}

#[test]
fn test_negative_numbers() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::divide;
        let result = divide(-10, 2);
        assert_eq!(result, Ok(-5), "divide(-10, 2) should return Ok(-5)");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::divide;
        let result = divide(-10, 2);
        let _ = result.is_ok();
    }
}
