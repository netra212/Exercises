#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_sunny_match_arm() {
    let source_code = get_source_code();
    let has_placeholder = source_code.contains("PLACEHOLDER1");
    let has_sunny_arm = source_code.contains(r#""sunny" => println!("Great day for a walk!")"#) && !has_placeholder;
    assert!(has_sunny_arm, "Should have correct sunny match arm: '\"sunny\" => println!(\"Great day for a walk!\")' - replace PLACEHOLDER1!");
}

#[test]
fn test_rainy_match_arm() {
    let source_code = get_source_code();
    let has_placeholder = source_code.contains("PLACEHOLDER2");
    let has_rainy_arm = source_code.contains(r#""rainy" => println!("Bring an umbrella!")"#) && !has_placeholder;
    assert!(has_rainy_arm, "Should have correct rainy match arm: '\"rainy\" => println!(\"Bring an umbrella!\")' - replace PLACEHOLDER2!");
}

#[test]
fn test_snowy_match_arm() {
    let source_code = get_source_code();
    let has_placeholder = source_code.contains("PLACEHOLDER3");
    let has_snowy_arm = source_code.contains(r#""snowy" => println!("Perfect for hot chocolate!")"#) && !has_placeholder;
    assert!(has_snowy_arm, "Should have correct snowy match arm: '\"snowy\" => println!(\"Perfect for hot chocolate!\")' - replace PLACEHOLDER3!");
}

#[test]
fn test_wildcard_pattern() {
    let source_code = get_source_code();
    let has_wrong_wildcard = source_code.contains(r#"_ => println!("Wrong wildcard message!")"#);
    let has_wildcard = source_code.contains(r#"_ => println!("Unknown weather")"#) && !has_wrong_wildcard;
    assert!(has_wildcard, "Should have wildcard pattern: '_ => println!(\"Unknown weather\")' - fix the wildcard message!");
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