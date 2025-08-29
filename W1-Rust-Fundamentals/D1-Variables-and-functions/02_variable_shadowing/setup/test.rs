#[test]
fn test_initial_variable_assignment() {
    let source_code = get_source_code();
    let has_correct_initial = source_code.contains("let number = 5");
    assert!(has_correct_initial, "Should assign initial number to 5, not 0 or other placeholder");
}

#[test]
fn test_first_shadowing_operation() {
    let source_code = get_source_code();
    let has_correct_shadowing = source_code.contains("let number = number + 1");
    assert!(has_correct_shadowing, "Should shadow with 'let number = number + 1', not adding 0");
}

#[test]
fn test_second_shadowing_operation() {
    let source_code = get_source_code();
    let has_correct_multiplication = source_code.contains("let number = number * 2");
    assert!(has_correct_multiplication, "Should shadow with 'let number = number * 2', not multiplying by 1");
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