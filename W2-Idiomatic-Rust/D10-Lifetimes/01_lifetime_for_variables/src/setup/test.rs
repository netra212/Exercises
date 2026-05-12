#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_find_longest_word_uses_iterator_methods() {
    let source_code = get_source_code();
    let has_iter_usage = source_code.contains(".iter()") || source_code.contains(".into_iter()");
    let has_max_usage = source_code.contains(".max") || source_code.contains("max_by");
    assert!(has_iter_usage && has_max_usage, "find_longest_word should use iterator methods to find the longest word");
}

#[test]
fn test_find_longest_word_functionality() {
    let words = vec!["hello", "rust", "programming", "world"];

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::find_longest_word;
        let result = find_longest_word(words);
        assert_eq!(result, "programming");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::find_longest_word;
        let result = find_longest_word(words);
        assert_eq!(result, "programming", "find_longest_word should return the longest word");
    }
}

#[test]
fn test_get_max_value_uses_references() {
    let source_code = get_source_code();
    let has_iter_max = source_code.contains(".iter().max()") || source_code.contains(".max()");
    assert!(has_iter_max, "get_max_value should use iterator max() method to return a reference");
}

#[test]
fn test_get_max_value_functionality() {
    let numbers = [10, 42, 7, 99, 15];

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::get_max_value;
        let result = get_max_value(&numbers);
        assert_eq!(*result, 99);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::get_max_value;
        let result = get_max_value(&numbers);
        assert_eq!(*result, 99, "get_max_value should return reference to maximum value");
    }
}

#[test]
fn test_safe_reference_access_avoids_references() {
    let source_code = get_source_code();
    let has_implementation = source_code.contains("into_iter") || source_code.contains("first") && source_code.contains("data") && !source_code.contains("None");
    assert!(has_implementation, "safe_reference_access should implement logic to safely extract data");
}

#[test]
fn test_safe_reference_access_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::safe_reference_access;
        let data = vec!["first".to_string(), "second".to_string()];
        let result = safe_reference_access(data);
        assert_eq!(result, Some("first".to_string()));

        let empty_data: Vec<String> = vec![];
        let result2 = safe_reference_access(empty_data);
        assert_eq!(result2, None);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::safe_reference_access;
        let data = vec!["first".to_string(), "second".to_string()];
        let result = safe_reference_access(data);
        assert_eq!(result, Some("first".to_string()), "should return owned first element");

        let empty_data: Vec<String> = vec![];
        let result2 = safe_reference_access(empty_data);
        assert_eq!(result2, None, "should return None for empty input");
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