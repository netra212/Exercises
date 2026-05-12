#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_extract_safe_data_returns_owned_data() {
    let source_code = get_source_code();
    let has_implementation = source_code.contains("input") && !source_code.contains("vec![]");
    assert!(has_implementation, "extract_safe_data should implement logic to return input data");
}

#[test]
fn test_extract_safe_data_functionality() {
    let input = vec!["hello".to_string(), "world".to_string()];

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::extract_safe_data;
        let result = extract_safe_data(input);
        assert_eq!(result, vec!["hello".to_string(), "world".to_string()]);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::extract_safe_data;
        let result = extract_safe_data(input);
        assert_eq!(result, vec!["hello".to_string(), "world".to_string()], "should return the same data safely");
    }
}

#[test]
fn test_safe_string_operations_uses_owned_data() {
    let source_code = get_source_code();
    let uses_format_or_plus = source_code.contains("format!") || source_code.contains("base + ") || source_code.contains("push_str");
    assert!(uses_format_or_plus, "safe_string_operations should combine owned strings using format!, +, or push_str");
}

#[test]
fn test_safe_string_operations_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::safe_string_operations;
        let result = safe_string_operations("Hello".to_string(), " World!".to_string());
        assert_eq!(result, "Hello World!");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::safe_string_operations;
        let result = safe_string_operations("Hello".to_string(), " World!".to_string());
        assert_eq!(result, "Hello World!", "should combine strings safely");
    }
}

#[test]
fn test_get_persistent_reference_returns_owned_value() {
    let source_code = get_source_code();
    let returns_copied = source_code.contains(".copied()") || source_code.contains("*") || source_code.contains("clone()");
    assert!(returns_copied, "get_persistent_reference should return owned values using copied(), clone(), or dereferencing");
}

#[test]
fn test_get_persistent_reference_functionality() {
    let numbers = [10, 20, 30];

    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::get_persistent_reference;
        let result = get_persistent_reference(&numbers);
        assert_eq!(result, Some(10));

        let empty: [i32; 0] = [];
        let result2 = get_persistent_reference(&empty);
        assert_eq!(result2, None);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::get_persistent_reference;
        let result = get_persistent_reference(&numbers);
        assert_eq!(result, Some(10), "should return owned copy of first element");

        let empty: [i32; 0] = [];
        let result2 = get_persistent_reference(&empty);
        assert_eq!(result2, None, "should return None for empty slice");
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