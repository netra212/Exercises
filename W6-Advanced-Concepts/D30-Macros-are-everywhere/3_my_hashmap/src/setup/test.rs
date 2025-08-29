#[test]
fn test_macro_pattern_defined() {
    let source_code = get_source_code();
    let has_macro = source_code.contains("macro_rules! hashmap");
    assert!(has_macro, "hashmap! macro should be defined");

    let has_pattern = source_code.contains("$key:expr") && source_code.contains("$value:expr");
    assert!(has_pattern, "Macro should define patterns for $key:expr and $value:expr");

    let has_arrow = source_code.contains("=>");
    assert!(has_arrow, "Macro pattern should use => to separate keys and values");
}

#[test]
fn test_macro_implementation() {
    let source_code = get_source_code();
    let has_repetition = source_code.contains("$(") && source_code.contains(")*");
    assert!(has_repetition, "Macro should use repetition with $() and *");

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::{create_empty, create_scores, create_single};

        let scores = create_scores();
        assert_eq!(scores.get("Alice"), Some(&100));
        assert_eq!(scores.get("Bob"), Some(&85));
        assert_eq!(scores.get("Carol"), Some(&92));

        let empty = create_empty();
        assert_eq!(empty.len(), 0, "Empty hashmap should have 0 entries");

        let single = create_single();
        assert_eq!(single.len(), 1, "Single entry hashmap should have 1 entry");
        assert_eq!(single.get("key"), Some(&"value"));
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let has_insert = source_code.contains("insert");
        assert!(has_insert, "Macro body should use insert() to add key-value pairs to the HashMap");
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
