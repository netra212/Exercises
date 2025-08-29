#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_calculate_area_explicit_function() {
    let source_code = get_source_code();
    let has_function = source_code.contains("fn calculate_area_explicit(width: i32, height: i32) -> i32");
    assert!(has_function, "Should define calculate_area_explicit function with correct signature");
}

#[test]
fn test_calculate_area_explicit_return() {
    let source_code = get_source_code();
    let has_return = source_code.contains("return width * height") && !source_code.contains("return 0");
    assert!(has_return, "Should use explicit return statement with 'return width * height'");
}

#[test]
fn test_calculate_perimeter_idiomatic_function() {
    let source_code = get_source_code();
    let has_function = source_code.contains("fn calculate_perimeter_idiomatic(length: i32, width: i32) -> i32");
    assert!(has_function, "Should define calculate_perimeter_idiomatic function with correct signature");
}

#[test]
fn test_calculate_perimeter_idiomatic_return() {
    let source_code = get_source_code();
    let has_idiomatic_return = source_code.contains("2 * (length + width)") && !source_code.contains("0 // TODO");
    assert!(has_idiomatic_return, "Should use idiomatic return with '2 * (length + width)' (no semicolon)");
}

#[test]
fn test_display_welcome_function() {
    let source_code = get_source_code();
    let has_function = source_code.contains("fn display_welcome()");
    assert!(has_function, "Should define display_welcome function with no parameters");
}

#[test]
fn test_display_welcome_println() {
    let source_code = get_source_code();
    let has_println = source_code.contains("println!(\"Welcome to the Geometry Calculator!\")") && !source_code.contains("PLACEHOLDER MESSAGE");
    assert!(has_println, "Should print 'Welcome to the Geometry Calculator!' message");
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