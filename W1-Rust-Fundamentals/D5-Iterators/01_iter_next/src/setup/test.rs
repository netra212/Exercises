#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_get_first_celestial_body_functionality() {
    let source_code = get_source_code();
    let has_iter_next = source_code.contains(".iter().next()");
    assert!(has_iter_next, "get_first_celestial_body should use .iter().next() to get first element");
}

#[test]
fn test_get_next_two_bodies_functionality() {
    let source_code = get_source_code();
    let has_iter_creation = source_code.contains(".iter()");
    let has_multiple_next = source_code.matches(".next()").count() >= 2;
    assert!(has_iter_creation && has_multiple_next, "get_next_two_bodies should create iterator and call .next() multiple times");
}

#[test]
fn test_consume_remaining_bodies_functionality() {
    let source_code = get_source_code();
    let has_skip = source_code.contains(".skip(");
    let has_collect = source_code.contains(".collect()");
    assert!(has_skip && has_collect, "consume_remaining_bodies should use .skip() and .collect() methods");
}

#[test]
fn test_iterate_until_found_functionality() {
    let source_code = get_source_code();
    let has_position = source_code.contains(".position(");
    assert!(has_position, "iterate_until_found should use .position() method to find element index");
}

#[test]
fn test_function_implementations() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{get_first_celestial_body, get_next_two_bodies, consume_remaining_bodies, iterate_until_found};

        let test_bodies = ["A", "B", "C", "D"];

        // Test first element
        let first = get_first_celestial_body(&test_bodies);
        assert_eq!(first, Some("A".to_string()));

        // Test first two elements
        let (first, second) = get_next_two_bodies(&test_bodies);
        assert_eq!(first, Some("A".to_string()));
        assert_eq!(second, Some("B".to_string()));

        // Test skipping and collecting
        let remaining = consume_remaining_bodies(&test_bodies, 2);
        assert_eq!(remaining, vec!["C".to_string(), "D".to_string()]);

        // Test finding position
        let pos = iterate_until_found(&test_bodies, "C");
        assert_eq!(pos, Some(2));
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{get_first_celestial_body, get_next_two_bodies, consume_remaining_bodies, iterate_until_found};

        let test_bodies = ["A", "B", "C", "D"];

        // These should work when students implement correctly
        let first = get_first_celestial_body(&test_bodies);
        assert!(first.is_some(), "get_first_celestial_body should return Some value");

        let (first, second) = get_next_two_bodies(&test_bodies);
        assert!(first.is_some() && second.is_some(), "get_next_two_bodies should return two Some values");

        let remaining = consume_remaining_bodies(&test_bodies, 1);
        assert!(!remaining.is_empty(), "consume_remaining_bodies should return non-empty vector");

        let pos = iterate_until_found(&test_bodies, "A");
        assert!(pos.is_some(), "iterate_until_found should find existing element");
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