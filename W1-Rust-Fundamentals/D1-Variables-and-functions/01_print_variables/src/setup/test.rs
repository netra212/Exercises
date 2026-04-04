#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_create_simple_greeting() {
    let source_code = get_source_code();
    let has_hello_rust = source_code
        .lines()
        .any(|line| !line.trim().starts_with("//") && line.contains("\"Hello, Rust!\""));
    assert!(has_hello_rust, "Code should contain the string literal \"Hello, Rust!\"");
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

