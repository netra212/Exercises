#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_initial_number() {
    let source_code = get_source_code();
    let has_initial_number = source_code.contains("let number = 5");
    assert!(has_initial_number, "Should start with 'let number = 5'");
}

#[test]
fn test_first_shadowing() {
    let source_code = get_source_code();
    let has_first_shadow = source_code.contains("let number = number + 1");
    assert!(has_first_shadow, "Should have first shadowing: 'let number = number + 1'");
}

#[test]
fn test_second_shadowing() {
    let source_code = get_source_code();
    let has_second_shadow = source_code.contains("let number = number * 2");
    assert!(has_second_shadow, "Should have second shadowing: 'let number = number * 2'");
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