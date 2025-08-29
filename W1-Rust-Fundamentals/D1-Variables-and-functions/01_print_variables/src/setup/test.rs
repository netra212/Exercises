#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_create_simple_greeting() {
    let source_code = get_source_code();
    let contains_rust = source_code.contains("Rust");
    let not_contains_world = !source_code.contains("World");
    assert!(contains_rust, "Code should contain 'Rust'");
    assert!(not_contains_world, "Code should NOT contain 'World'");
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

