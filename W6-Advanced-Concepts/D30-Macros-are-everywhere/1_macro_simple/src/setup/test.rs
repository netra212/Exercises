#[test]
fn test_macro_definition() {
    let source_code = get_source_code();

    // Check for the complete macro definition pattern
    let has_macro_def = source_code.contains("macro_rules! alert");
    assert!(has_macro_def,
            "Should define alert! macro using 'macro_rules! alert'");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        // Test that the macro compiles and works correctly
        use crate::setup::solution::run_demo;
        run_demo(); // Should not panic
    }
}

#[test]
fn test_empty_pattern() {
    let source_code = get_source_code();

    // Look for the pattern more strictly - should have () => with content
    let lines: Vec<&str> = source_code.lines().collect();
    let has_empty_pattern = lines.iter().any(|line| {
        let trimmed = line.trim();
        trimmed.contains("() =>") && !trimmed.starts_with("//")
    });

    assert!(has_empty_pattern,
            "alert! macro should have an empty pattern () => {{ ... }} (not just in comments)");

    // Check that Alert: is in a non-comment line within macro
    let in_macro_block = source_code.contains("macro_rules!") &&
                        source_code.split("macro_rules!").any(|part|
                            part.lines().any(|line|
                                line.contains("Alert:") && !line.trim().starts_with("//")
                            )
                        );
    assert!(in_macro_block,
            "Empty pattern should print \"🔔 Alert: System notification\" (not just in comments)");
}

#[test]
fn test_name_pattern() {
    let source_code = get_source_code();

    // Check for level pattern more strictly
    let lines: Vec<&str> = source_code.lines().collect();
    let has_level_pattern = lines.iter().any(|line| {
        let trimmed = line.trim();
        !trimmed.starts_with("//") &&
        (trimmed.contains("($level:expr)") ||
         trimmed.contains("( $level:expr )") ||
         trimmed.contains("($level: expr)"))
    });

    assert!(has_level_pattern,
            "alert! macro should have a pattern that accepts a level: ($level:expr) => {{ ... }} (not just in comments)");

    // Check that $level is used in interpolation within macro
    let has_interpolation = source_code.contains("macro_rules!") &&
                           source_code.split("macro_rules!").any(|part|
                               part.contains("$level") &&
                               (part.contains("{}") || part.contains("{:?}"))
                           );
    assert!(has_interpolation,
            "Level pattern should use $level in the println! macro (not just in comments)");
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
