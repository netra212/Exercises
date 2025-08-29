#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_get_element_safely_uses_get_method() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_get = source_code.contains(".get(");
        assert!(has_get, "get_element_safely should use .get() method for safe access");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .get()
        let source_code = get_source_code();
        let has_get = source_code.contains(".get(");
        assert!(has_get, "get_element_safely should use .get() method for safe access");
    }
}

#[test]
fn test_get_with_bounds_check_uses_pattern_matching() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_pattern_match = source_code.contains("match") || source_code.contains("if let") || source_code.contains(".unwrap_or(");
        assert!(has_pattern_match, "get_with_bounds_check should use pattern matching or unwrap_or for handling Option");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement pattern matching
        let source_code = get_source_code();
        let has_pattern_match = source_code.contains("match ") || source_code.contains("if let ") || source_code.contains(".unwrap_or(");
        assert!(has_pattern_match, "get_with_bounds_check should use pattern matching or unwrap_or for handling Option");
    }
}

#[test]
fn test_slice_vector_uses_slicing() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_slice = source_code.contains("[") && source_code.contains("..") || source_code.contains(".iter().take(") || source_code.contains(".iter().skip(");
        assert!(has_slice, "slice_vector should use slice syntax [start..end] or iterator methods");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement slicing
        let source_code = get_source_code();
        let has_slice = source_code.contains("[") && source_code.contains("..") || source_code.contains(".iter().take(") || source_code.contains(".iter().skip(");
        assert!(has_slice, "slice_vector should use slice syntax [start..end] or iterator methods");
    }
}

#[test]
fn test_check_vector_properties_uses_methods() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_len = source_code.contains(".len()");
        let has_is_empty = source_code.contains(".is_empty()");
        let has_contains = source_code.contains(".contains(");
        assert!(has_len && has_is_empty && has_contains, "check_vector_properties should use .len(), .is_empty(), and .contains() methods");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement vector methods
        let source_code = get_source_code();
        let has_len = source_code.contains(".len()");
        let has_is_empty = source_code.contains(".is_empty()");
        let has_contains = source_code.contains(".contains(");
        assert!(has_len && has_is_empty && has_contains, "check_vector_properties should use .len(), .is_empty(), and .contains() methods");
    }
}

#[test]
fn test_functions_return_correct_types() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{get_element_safely, get_with_bounds_check, slice_vector, check_vector_properties};

        let colors: Vec<String> = vec!["red".to_string(), "blue".to_string(), "green".to_string()];
        let scores = [85, 92, 78, 96, 88];

        // Test safe access
        let result = get_element_safely(&colors, 1);
        assert_eq!(result, Some("blue".to_string()));

        // Test bounds check
        let result = get_with_bounds_check(&colors, 10);
        assert_eq!(result, "Not found");

        // Test slicing
        let slice = slice_vector(&scores, 1, 4);
        assert_eq!(slice, vec![92, 78, 96]);

        // Test properties
        let (length, is_empty, contains_78) = check_vector_properties(&scores);
        assert_eq!(length, 5);
        assert_eq!(is_empty, false);
        assert_eq!(contains_78, true);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{get_element_safely, get_with_bounds_check, slice_vector, check_vector_properties};

        let colors: Vec<String> = vec!["red".to_string(), "blue".to_string(), "green".to_string()];
        let scores = [85, 92, 78, 96, 88];

        // Test safe access
        let result = get_element_safely(&colors, 1);
        assert_eq!(result, Some("blue".to_string()), "get_element_safely should return Some with correct value for valid index");
        let result = get_element_safely(&colors, 10);
        assert_eq!(result, None, "get_element_safely should return None for invalid index");

        // Test bounds check
        let result = get_with_bounds_check(&colors, 1);
        assert_eq!(result, "blue", "get_with_bounds_check should return correct value for valid index");
        let result = get_with_bounds_check(&colors, 10);
        assert_eq!(result, "Not found", "get_with_bounds_check should return 'Not found' for invalid index");

        // Test slicing
        let slice = slice_vector(&scores, 1, 4);
        assert_eq!(slice, vec![92, 78, 96], "slice_vector should return correct slice from start to end (exclusive)");

        // Test properties
        let (length, is_empty, contains_78) = check_vector_properties(&scores);
        assert_eq!(length, 5, "check_vector_properties should return correct length");
        assert_eq!(is_empty, false, "check_vector_properties should return false for non-empty vector");
        assert_eq!(contains_78, true, "check_vector_properties should return true when vector contains 78");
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