#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_weather_boolean_values() {
    let source_code = get_source_code();
    let has_sunny_true = source_code.contains("let is_sunny = true;");
    let has_umbrella_false = source_code.contains("let has_umbrella = false;");
    assert!(has_sunny_true, "Should set is_sunny = true - it's a sunny day!");
    assert!(has_umbrella_false, "Should set has_umbrella = false - no umbrella needed!");
}

#[test]
fn test_weather_logical_condition() {
    let source_code = get_source_code();
    let has_correct_condition = source_code.contains("if is_sunny && !has_umbrella");
    assert!(has_correct_condition, "Should use logical AND with negation: 'if is_sunny && !has_umbrella' - sunny AND no umbrella!");
}

#[test]
fn test_weekend_boolean_values() {
    let source_code = get_source_code();
    let has_weekend_true = source_code.contains("let is_weekend = true;");
    let has_homework_false = source_code.contains("let has_homework = false;");
    assert!(has_weekend_true, "Should set is_weekend = true - it's the weekend!");
    assert!(has_homework_false, "Should set has_homework = false - no homework to do!");
}

#[test]
fn test_weekend_logical_condition() {
    let source_code = get_source_code();
    let has_correct_condition = source_code.contains("if is_weekend || !has_homework");
    assert!(has_correct_condition, "Should use logical OR with negation: 'if is_weekend || !has_homework' - weekend OR no homework!");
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