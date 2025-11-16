#[test]
fn test_basic_select_pattern() {
    let source_code = get_source_code();
    let has_basic_pattern = source_code.contains("($table:expr)") && source_code.contains("format!");
    assert!(has_basic_pattern, "access_log! macro should have a basic pattern that uses format! to generate SQL");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        crate::setup::solution::main();
    }
}

#[test]
fn test_where_clause_pattern() {
    let source_code = get_source_code();
    let has_where_pattern = source_code.contains("where $condition:expr") || source_code.contains("where $");
    assert!(has_where_pattern, "access_log! macro should have a WHERE clause pattern");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        crate::setup::solution::main();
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
