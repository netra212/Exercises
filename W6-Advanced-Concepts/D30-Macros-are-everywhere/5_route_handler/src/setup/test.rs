#[test]
fn test_get_route_implementation() {
    let source_code = get_source_code();
    let has_get_pattern = source_code.contains("(GET $path:expr => $handler:expr)");
    assert!(has_get_pattern, "metric_route! macro should have a GET pattern matching arm");

    let has_get_println = source_code.contains(r#"println!("Registering GET {} -> handler", $path);"#);
    assert!(has_get_println, "GET arm should print registration message with path");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        // Compile-time test - if solution compiles, the macro works
        use crate::setup::solution::register_routes;
        register_routes();
    }
}

#[test]
fn test_post_route_implementation() {
    let source_code = get_source_code();
    let has_post_pattern = source_code.contains("(POST $path:expr => $handler:expr)");
    assert!(has_post_pattern, "metric_route! macro should have a POST pattern matching arm");

    let has_post_println = source_code.contains(r#"println!("Registering POST {} -> handler", $path);"#);
    assert!(has_post_println, "POST arm should print registration message with path");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        // Compile-time test - if solution compiles, the macro works
        use crate::setup::solution::register_routes;
        register_routes();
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
