#[test]
fn test_multiple_trait_bounds() {
    let source_code = get_source_code();
    let has_debug_clone = source_code.contains("Debug + Clone") || source_code.contains("Clone + Debug");
    assert!(has_debug_clone, "print_and_clone should use multiple trait bounds: Debug + Clone");
}

#[test]
fn test_partial_eq_bound() {
    let source_code = get_source_code();
    let has_partial_eq = source_code.contains("PartialEq");
    assert!(has_partial_eq, "Functions should use PartialEq trait bound for comparison");
}

#[test]
fn test_print_and_clone() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::print_and_clone;

        let original = "test".to_string();
        let cloned = print_and_clone(original.clone());
        assert_eq!(original, cloned);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::print_and_clone;

        let original = "test".to_string();
        let cloned = print_and_clone(original.clone());
        assert_eq!(original, cloned, "Should return a clone of the input");
    }
}

#[test]
fn test_compare_and_display() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::compare_and_display;

        assert_eq!(compare_and_display(42, 42), true);
        assert_eq!(compare_and_display(42, 24), false);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::compare_and_display;

        assert_eq!(compare_and_display(42, 42), true, "Should return true for equal items");
        assert_eq!(compare_and_display(42, 24), false, "Should return false for different items");
    }
}

#[test]
fn test_process_collection() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::process_collection;

        let original = vec![1, 2, 3];
        let processed = process_collection(original.clone());
        assert_eq!(original, processed);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::process_collection;

        let original = vec![1, 2, 3];
        let processed = process_collection(original.clone());
        assert_eq!(original, processed, "Should return a clone of the input collection");
    }
}

#[test]
fn test_find_and_display() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::find_and_display;

        let items = vec![1, 2, 3, 4, 5];
        assert_eq!(find_and_display(items.clone(), 3), Some(3));
        assert_eq!(find_and_display(items, 10), None);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::find_and_display;

        let items = vec![1, 2, 3, 4, 5];
        assert_eq!(find_and_display(items.clone(), 3), Some(3), "Should find existing item");
        assert_eq!(find_and_display(items, 10), None, "Should return None for non-existing item");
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