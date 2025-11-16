#[test]
fn test_valid_price() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::validate_price;
        let result = validate_price(49.99);
        assert_eq!(result, Ok(49.99), "validate_price(49.99) should return Ok(49.99)");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::validate_price;
        let result = validate_price(49.99);
        let _ = result.is_ok();
    }
}

#[test]
fn test_zero_price() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::validate_price;
        let result = validate_price(0.0);
        assert!(result.is_err(), "validate_price(0.0) should return an error");
        let err_msg = result.unwrap_err();
        assert!(err_msg.contains("greater than zero") || err_msg.contains("zero"),
                "Error message should mention price must be greater than zero");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::validate_price;
        let result = validate_price(0.0);
        let _ = result.is_err();
    }
}

#[test]
fn test_negative_price() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::validate_price;
        let result = validate_price(-10.0);
        assert!(result.is_err(), "validate_price(-10.0) should return an error");
        let err_msg = result.unwrap_err();
        assert!(err_msg.contains("greater than zero") || err_msg.contains("zero"),
                "Error message should mention price must be greater than zero");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::validate_price;
        let result = validate_price(-10.0);
        let _ = result.is_err();
    }
}

#[test]
fn test_expensive_price() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::validate_price;
        let result = validate_price(15000.0);
        assert!(result.is_err(), "validate_price(15000.0) should return an error");
        let err_msg = result.unwrap_err();
        assert!(err_msg.contains("10,000") || err_msg.contains("exceed"),
                "Error message should mention price cannot exceed $10,000");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::validate_price;
        let result = validate_price(15000.0);
        let _ = result.is_err();
    }
}
