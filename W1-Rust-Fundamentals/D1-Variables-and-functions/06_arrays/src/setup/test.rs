#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_cities_array_declaration() {
    let source_code = get_source_code();
    let has_correct_array = source_code.contains("let cities = [\"Tokyo\", \"London\", \"Sydney\"]");
    assert!(has_correct_array, "Should declare cities array as: let cities = [\"Tokyo\", \"London\", \"Sydney\"];");
}

#[test]
fn test_array_contains_tokyo() {
    let source_code = get_source_code();
    let has_tokyo = source_code.contains("\"Tokyo\"") && !source_code.contains("PLACEHOLDER");
    assert!(has_tokyo, "Array should contain \"Tokyo\" and not use placeholders");
}

#[test]
fn test_array_contains_london() {
    let source_code = get_source_code();
    let has_london = source_code.contains("\"London\"") && !source_code.contains("PLACEHOLDER");
    assert!(has_london, "Array should contain \"London\" and not use placeholders");
}

#[test]
fn test_array_contains_sydney() {
    let source_code = get_source_code();
    let has_sydney = source_code.contains("\"Sydney\"") && !source_code.contains("PLACEHOLDER");
    assert!(has_sydney, "Array should contain \"Sydney\" and not use placeholders");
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