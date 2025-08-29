#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_take_ring_ownership() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::take_ring_ownership;
        let result = take_ring_ownership("Test Ring".to_string());
        assert!(result.contains("Test Ring"));
    }

    let source_code = get_source_code();
    let modifies_string = source_code.contains(".push_str(") || source_code.contains("format!(");
    let takes_ownership = source_code.contains("ring: String");
    assert!(modifies_string && takes_ownership, "take_ring_ownership should take ownership and modify the string");
}

#[test]
fn test_borrow_ring_safely() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::borrow_ring_safely;
        let rings = vec!["Test Ring".to_string()];
        let result = borrow_ring_safely(&rings);
        assert!(!result.is_empty());
    }

    let source_code = get_source_code();
    let uses_slice_ref = source_code.contains("&[String]") || source_code.contains("rings: &");
    let uses_iteration = source_code.contains(".first()") || source_code.contains(".iter()");
    assert!(uses_slice_ref && uses_iteration, "borrow_ring_safely should use immutable borrowing and iteration methods");
}

#[test]
fn test_corrupt_ring_power() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::corrupt_ring_power;
        let mut ring = "Pure Ring".to_string();
        let was_corrupted = corrupt_ring_power(&mut ring);
        assert!(was_corrupted);
        assert!(ring.contains("corrupted"));
    }

    let source_code = get_source_code();
    let uses_mut_ref = source_code.contains("&mut String") || source_code.contains("ring: &mut");
    let modifies_content = source_code.contains(".push_str(") || source_code.contains(".contains(");
    assert!(uses_mut_ref && modifies_content, "corrupt_ring_power should use mutable borrowing and string modification");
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