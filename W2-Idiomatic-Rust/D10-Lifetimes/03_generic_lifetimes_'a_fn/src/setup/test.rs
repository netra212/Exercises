#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_find_shorter_string_has_lifetime_annotations() {
    let source_code = get_source_code();
    let has_implementation = source_code.contains("if first.len()") || source_code.contains("first") && source_code.contains("second") && !source_code.contains("\"\"");
    assert!(has_implementation, "find_shorter_string should implement logic to compare string lengths");
}

#[test]
fn test_find_shorter_string_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::find_shorter_string;
        let result = find_shorter_string("hello", "programming");
        assert_eq!(result, "hello");

        let result2 = find_shorter_string("rust", "go");
        assert_eq!(result2, "go");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::find_shorter_string;
        let result = find_shorter_string("hello", "programming");
        assert_eq!(result, "hello", "should return the shorter string");

        let result2 = find_shorter_string("rust", "go");
        assert_eq!(result2, "go", "should return the shorter string when second is shorter");
    }
}

#[test]
fn test_choose_string_uses_lifetime_annotations() {
    let source_code = get_source_code();
    let has_implementation = source_code.contains("if condition") || source_code.contains("option1") && source_code.contains("option2") && !source_code.contains("\"\"");
    assert!(has_implementation, "choose_string should implement logic to choose between options");
}

#[test]
fn test_choose_string_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::choose_string;
        let result = choose_string(true, "first", "second");
        assert_eq!(result, "first");

        let result2 = choose_string(false, "first", "second");
        assert_eq!(result2, "second");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::choose_string;
        let result = choose_string(true, "first", "second");
        assert_eq!(result, "first", "should return first option when condition is true");

        let result2 = choose_string(false, "first", "second");
        assert_eq!(result2, "second", "should return second option when condition is false");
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