#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_repeat_message_uses_closure() {
    let source_code = get_source_code();
    let has_closure = source_code.contains(".map(");
    assert!(has_closure, "repeat_message should use .map() with a closure to repeat the message");
}

#[test]
fn test_repeat_message_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::repeat_message;
        let result = repeat_message("Hello", 3);
        assert_eq!(result.len(), 3);
        assert_eq!(result, vec!["Hello", "Hello", "Hello"]);

        let result2 = repeat_message("Rust", 4);
        assert_eq!(result2, vec!["Rust", "Rust", "Rust", "Rust"]);

        let result3 = repeat_message("Test", 2);
        assert_eq!(result3, vec!["Test", "Test"]);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::repeat_message;
        let result = repeat_message("Hello", 3);
        assert_eq!(result.len(), 3, "repeat_message should return vector with correct length - implement the function!");
        assert_eq!(result, vec!["Hello", "Hello", "Hello"], "repeat_message should repeat the message correctly!");

        let result2 = repeat_message("Rust", 4);
        assert_eq!(result2, vec!["Rust", "Rust", "Rust", "Rust"], "repeat_message should work with different inputs!");

        let result3 = repeat_message("Test", 2);
        assert_eq!(result3, vec!["Test", "Test"], "repeat_message should work with different counts!");
    }
}

#[test]
fn test_find_items_containing_uses_filter() {
    let source_code = get_source_code();
    let has_filter = source_code.contains(".filter(") && source_code.contains("contains");
    assert!(has_filter, "find_items_containing should use filter with a closure that uses contains");
}

#[test]
fn test_find_items_containing_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::find_items_containing;
        let items = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
        let result = find_items_containing(&items, "l");
        assert_eq!(result.len(), 2);
        assert_eq!(result, vec!["hello", "world"]);

        let result2 = find_items_containing(&items, "r");
        assert_eq!(result2, vec!["world", "rust"]);

        let result3 = find_items_containing(&items, "o");
        assert_eq!(result3, vec!["hello", "world"]);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::find_items_containing;
        let items = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
        let result = find_items_containing(&items, "l");
        assert_eq!(result.len(), 2, "find_items_containing should filter items - implement the function!");
        assert_eq!(result, vec!["hello", "world"], "find_items_containing should return correct filtered items!");

        let result2 = find_items_containing(&items, "r");
        assert_eq!(result2, vec!["world", "rust"], "find_items_containing should work with different patterns!");

        let result3 = find_items_containing(&items, "o");
        assert_eq!(result3, vec!["hello", "world"], "find_items_containing should find all matching items!");
    }
}

#[test]
fn test_create_formatter_returns_closure() {
    let source_code = get_source_code();
    let has_impl_fn = source_code.contains("impl Fn") && source_code.contains("move");
    assert!(has_impl_fn, "create_formatter should return impl Fn with move keyword");
}

#[test]
fn test_create_formatter_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::create_formatter;
        let formatter = create_formatter("INFO");
        let result = formatter("System ready");
        assert_eq!(result, "INFO: System ready");

        let error_formatter = create_formatter("ERROR");
        assert_eq!(error_formatter("Connection failed"), "ERROR: Connection failed");
        assert_eq!(error_formatter("Timeout occurred"), "ERROR: Timeout occurred");

        let debug_formatter = create_formatter("DEBUG");
        assert_eq!(debug_formatter("Variable value: 42"), "DEBUG: Variable value: 42");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::create_formatter;
        let formatter = create_formatter("INFO");
        let result = formatter("System ready");
        assert_eq!(result, "INFO: System ready", "create_formatter should include prefix in result - implement the function!");

        let error_formatter = create_formatter("ERROR");
        assert_eq!(error_formatter("Connection failed"), "ERROR: Connection failed", "create_formatter should work with different prefixes!");
        assert_eq!(error_formatter("Timeout occurred"), "ERROR: Timeout occurred", "create_formatter should work with different messages!");

        let debug_formatter = create_formatter("DEBUG");
        assert_eq!(debug_formatter("Variable value: 42"), "DEBUG: Variable value: 42", "create_formatter should capture the prefix properly!");
    }
}

#[test]
fn test_apply_multiple_times_uses_loop() {
    let source_code = get_source_code();
    let has_loop = source_code.contains("for ") || source_code.contains("loop") || source_code.contains(".fold(");
    assert!(has_loop, "apply_multiple_times should use a loop or fold to call the closure multiple times");
}

#[test]
fn test_apply_multiple_times_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::apply_multiple_times;
        let result = apply_multiple_times(2, |x| x * 2, 3);
        assert_eq!(result, 16); // 2 -> 4 -> 8 -> 16

        let result2 = apply_multiple_times(5, |x| x + 1, 4);
        assert_eq!(result2, 9); // 5 -> 6 -> 7 -> 8 -> 9

        let result3 = apply_multiple_times(10, |x| x - 3, 2);
        assert_eq!(result3, 4); // 10 -> 7 -> 4

        let result4 = apply_multiple_times(1, |x| x * 3, 0);
        assert_eq!(result4, 1); // No transformations
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::apply_multiple_times;
        let result = apply_multiple_times(2, |x| x * 2, 3);
        assert_eq!(result, 16, "apply_multiple_times should transform the value 3 times - implement the function!");

        let result2 = apply_multiple_times(5, |x| x + 1, 4);
        assert_eq!(result2, 9, "apply_multiple_times should work with addition operation!");

        let result3 = apply_multiple_times(10, |x| x - 3, 2);
        assert_eq!(result3, 4, "apply_multiple_times should work with subtraction operation!");

        let result4 = apply_multiple_times(1, |x| x * 3, 0);
        assert_eq!(result4, 1, "apply_multiple_times should handle zero iterations!");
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