#[test]
fn test_format_price_doctests() {
    let source_code = get_source_code();

    // Check for doctest examples in format_price function
    let has_format_price_example = source_code.contains("# use W6_D27_05_doctest::format_price;")
        || source_code.contains("use W6_D27_05_doctest::format_price;");
    assert!(has_format_price_example, "format_price function should have doctest examples with imports");

    let has_assert_eq = source_code.contains("assert_eq!(formatted, \"$49.99\")")
        || source_code.contains("assert_eq!");
    assert!(has_assert_eq, "format_price function doctests should use assert_eq! to verify results");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::format_price;

        // Test the actual function
        assert_eq!(format_price(49.99), "$49.99", "format_price(49.99) should return \"$49.99\"");
        assert_eq!(format_price(1000.0), "$1000.00", "format_price(1000.0) should return \"$1000.00\"");
    }
}

#[test]
fn test_calculate_total_doctests() {
    let source_code = get_source_code();

    // Check for doctest examples in calculate_total function
    let has_calculate_total_example = source_code.contains("# use W6_D27_05_doctest::calculate_total;")
        || source_code.contains("use W6_D27_05_doctest::calculate_total;");
    assert!(has_calculate_total_example, "calculate_total function should have doctest examples with imports");

    let has_ok_test = source_code.contains("assert_eq!(result, Ok(")
        || source_code.contains("Ok(149.97)");
    assert!(has_ok_test, "calculate_total function doctests should test successful calculation");

    let has_err_test = source_code.contains("assert!(result.is_err())")
        || source_code.contains("is_err");
    assert!(has_err_test, "calculate_total function doctests should test zero quantity");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::calculate_total;

        // Test the actual function
        assert_eq!(calculate_total(49.99, 3), Ok(149.97), "calculate_total(49.99, 3) should return Ok(149.97)");
        assert!(calculate_total(49.99, 0).is_err(), "calculate_total(49.99, 0) should return Err");
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../lib.rs")
    }
}
