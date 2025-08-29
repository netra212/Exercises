#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_colors_array_correct() {
    let source_code = get_source_code();
    let has_correct_colors = source_code.contains(r#"let colors = ["Red", "Green", "Blue", "Yellow"]"#);
    assert!(has_correct_colors, "Should have correct colors array assignment: let colors = [\"Red\", \"Green\", \"Blue\", \"Yellow\"] - replace the placeholders!");
}

#[test]
fn test_for_loop_syntax() {
    let source_code = get_source_code();
    let has_wrong_syntax = source_code.contains("for wrong_var in");
    let has_correct_syntax = source_code.contains("for color in colors") && !has_wrong_syntax;
    assert!(has_correct_syntax, "Should use correct for loop syntax: 'for color in colors' - not 'for wrong_var in []'!");
}

#[test]
fn test_println_variable() {
    let source_code = get_source_code();
    let has_correct_variable = source_code.contains(r#"println!("Color: {}", color);"#);
    assert!(has_correct_variable, "Should print the correct variable: 'println!(\"Color: {{}}\", color);' - make sure variable names match!");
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