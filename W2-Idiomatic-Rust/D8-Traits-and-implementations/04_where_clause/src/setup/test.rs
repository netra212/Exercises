#[test]
fn test_where_clause_syntax() {
    let source_code = get_source_code();
    let has_where_clause = source_code.contains("where");
    assert!(has_where_clause, "Functions should use where clauses for trait bounds");
}

#[test]
fn test_multiple_trait_bounds_in_where() {
    let source_code = get_source_code();
    let has_complex_bounds = source_code.contains("Debug + Display + Clone") ||
                             source_code.contains("Debug + Clone") ||
                             source_code.contains("Display + Clone");
    assert!(has_complex_bounds, "Should use multiple trait bounds in where clauses");
}

#[test]
fn test_process_and_display() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::process_and_display;

        let result = process_and_display(42);
        assert_eq!(result, 42);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::process_and_display;

        let result = process_and_display(42);
        assert_eq!(result, 42, "Should return the same value");
    }
}

#[test]
fn test_compare_complex_types() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::compare_complex_types;

        assert_eq!(compare_complex_types(42, 42), true);
        assert_eq!(compare_complex_types(42, 24), false);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::compare_complex_types;

        assert_eq!(compare_complex_types(42, 42), true, "Should return true for equal values");
        assert_eq!(compare_complex_types(42, 24), false, "Should return false for different values");
    }
}

#[test]
fn test_analyze_collection() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::analyze_collection;

        let items = vec![1, 2, 3, 2, 4];
        let (count, duplicate) = analyze_collection(items);
        assert_eq!(count, 5);
        assert_eq!(duplicate, Some(2));

        let unique_items = vec![1, 2, 3, 4];
        let (count2, duplicate2) = analyze_collection(unique_items);
        assert_eq!(count2, 4);
        assert_eq!(duplicate2, None);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::analyze_collection;

        let items = vec![1, 2, 3, 2, 4];
        let (count, duplicate) = analyze_collection(items);
        assert_eq!(count, 5, "Should return correct count");
        assert_eq!(duplicate, Some(2), "Should find first duplicate");

        let unique_items = vec![1, 2, 3, 4];
        let (count2, duplicate2) = analyze_collection(unique_items);
        assert_eq!(count2, 4);
        assert_eq!(duplicate2, None, "Should return None when no duplicates");
    }
}

#[test]
fn test_transform_and_validate() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::transform_and_validate;

        let result = transform_and_validate(42, |x| x);
        assert_eq!(result, Some(42));

        let result2 = transform_and_validate(42, |x| x + 1);
        assert_eq!(result2, None);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::transform_and_validate;

        let result: Option<i32> = transform_and_validate(42, |x| x);
        assert!(result.is_some(), "Identity transformation should return Some");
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