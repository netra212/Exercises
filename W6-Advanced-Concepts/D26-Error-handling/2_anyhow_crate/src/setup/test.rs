#[test]
fn test_context_usage() {
    let source_code = get_source_code();
    let has_context = source_code.contains(".context(");
    assert!(has_context, "parse_age_with should use .context() method to add error context");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::parse_age_with;
        let result = parse_age_with("abc");
        assert!(result.is_err(), "Should return error for invalid input");
        let err_msg = format!("{:?}", result.unwrap_err());
        assert!(err_msg.contains("Failed to parse") || err_msg.contains("parse"),
                "Error should include context message");
    }
}

#[test]
fn test_bail_usage() {
    let source_code = get_source_code();
    let has_bail = source_code.contains("bail!");
    assert!(has_bail, "parse_age_with should use anyhow::bail!() for validation errors");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::parse_age_with;

        let valid = parse_age_with("25");
        assert!(valid.is_ok(), "Should succeed for valid age");
        assert_eq!(valid.unwrap(), 25);

        let out_of_range = parse_age_with("200");
        assert!(out_of_range.is_err(), "Should return error for age out of range");
        let err_msg = format!("{:?}", out_of_range.unwrap_err());
        assert!(err_msg.contains("0") && err_msg.contains("150"),
                "Error should mention valid age range");
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../main.rs")
    }
}
