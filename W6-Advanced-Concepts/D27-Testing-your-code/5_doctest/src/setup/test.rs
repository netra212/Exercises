#[test]
fn test_add_doctests() {
    let source_code = get_source_code();

    // Check for doctest examples in add function
    let has_add_example = source_code.contains("# use W6_D27_05_doctest::add;")
        || source_code.contains("use W6_D27_05_doctest::add;");
    assert!(has_add_example, "add function should have doctest examples with imports");

    let has_assert_eq = source_code.contains("assert_eq!(result, 5)")
        || source_code.contains("assert_eq!");
    assert!(has_assert_eq, "add function doctests should use assert_eq! to verify results");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::add;

        // Test the actual function
        assert_eq!(add(2, 3), 5, "add(2, 3) should return 5");
        assert_eq!(add(0, 0), 0, "add(0, 0) should return 0");
    }
}

#[test]
fn test_divide_doctests() {
    let source_code = get_source_code();

    // Check for doctest examples in divide function
    let has_divide_example = source_code.contains("# use W6_D27_05_doctest::divide;")
        || source_code.contains("use W6_D27_05_doctest::divide;");
    assert!(has_divide_example, "divide function should have doctest examples with imports");

    let has_ok_test = source_code.contains("assert_eq!(result, Ok(")
        || source_code.contains("Ok(5)");
    assert!(has_ok_test, "divide function doctests should test successful division");

    let has_err_test = source_code.contains("assert!(result.is_err())")
        || source_code.contains("is_err");
    assert!(has_err_test, "divide function doctests should test division by zero");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::divide;

        // Test the actual function
        assert_eq!(divide(10, 2), Ok(5), "divide(10, 2) should return Ok(5)");
        assert!(divide(10, 0).is_err(), "divide(10, 0) should return Err");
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
