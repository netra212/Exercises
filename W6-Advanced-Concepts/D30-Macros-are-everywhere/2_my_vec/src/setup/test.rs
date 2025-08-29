#[test]
fn test_my_vec_macro_exists() {
    let source_code = get_source_code();
    let has_macro = source_code.contains("macro_rules!") && source_code.contains("my_vec");
    assert!(has_macro, "my_vec macro should be defined using macro_rules!");
}

#[test]
fn test_my_vec_repetition_pattern() {
    let source_code = get_source_code();
    let has_repetition = source_code.contains("$($element:expr),*") ||
                        source_code.contains("$( $element:expr ),*") ||
                        source_code.contains("$($element:expr),*$(,)?");
    assert!(has_repetition, "my_vec macro should use repetition pattern $($element:expr),*");
}

#[test]
fn test_my_vec_macro_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::my_vec;

        let empty: Vec<i32> = my_vec![];
        assert_eq!(empty, vec![], "my_vec![] should create an empty vector");

        let single = my_vec![42];
        assert_eq!(single, vec![42], "my_vec![42] should create vector with one element");

        let multiple = my_vec![1, 2, 3, 4, 5];
        assert_eq!(multiple, vec![1, 2, 3, 4, 5], "my_vec![1, 2, 3, 4, 5] should create vector with multiple elements");

        let strings = my_vec!["hello".to_string(), "world".to_string()];
        assert_eq!(strings, vec!["hello".to_string(), "world".to_string()], "my_vec! should work with String type");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_vec_new = source_code.contains("Vec::new()");
        let has_push = source_code.contains("push");
        assert!(has_vec_new && has_push, "my_vec macro should create a Vec and push elements");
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
