#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_create_character_backup() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::create_character_backup;
        let (original, backup) = create_character_backup("Mario");
        assert_eq!(original, backup);
        assert!(!original.is_empty());
    }

    let source_code = get_source_code();
    let uses_string_from = source_code.contains("String::from(");
    let uses_clone = source_code.contains(".clone()");
    assert!(uses_string_from && uses_clone, "create_character_backup should use String::from() and .clone() methods");
}

#[test]
fn test_demonstrate_copy_semantics() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::demonstrate_copy_semantics;
        let (lives1, lives2) = demonstrate_copy_semantics(5);
        assert_eq!(lives1, 5);
        assert_eq!(lives2, 5);
    }

    let source_code = get_source_code();
    let assigns_from_parameter = source_code.contains("= lives");
    assert!(assigns_from_parameter, "demonstrate_copy_semantics should demonstrate copying primitive values from the parameter");
}

#[test]
fn test_handle_ownership_transfer() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::handle_ownership_transfer;
        let result = handle_ownership_transfer("Luigi".to_string());
        assert!(result.contains("Luigi"));
    }

    let source_code = get_source_code();
    let uses_clone = source_code.contains(".clone()");
    let uses_format = source_code.contains("format!(");
    assert!(uses_clone && uses_format, "handle_ownership_transfer should use .clone() to prevent moves and format! for string creation");
}

#[test]
fn test_compare_memory_addresses() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::compare_memory_addresses;
        let (str1, str2, same_memory) = compare_memory_addresses("Peach");
        assert!(!str1.is_empty());
        assert!(!str2.is_empty());
        assert!(!same_memory); // Different String instances should have different heap addresses
    }

    let source_code = get_source_code();
    let uses_string_from = source_code.contains("String::from(");
    let uses_as_ptr = source_code.contains(".as_ptr()");
    assert!(uses_string_from && uses_as_ptr, "compare_memory_addresses should use String::from() and .as_ptr() for memory comparison");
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