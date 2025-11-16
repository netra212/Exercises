#[test]
fn test_my_vec_macro_exists() {
    let source_code = get_source_code();
    let has_macro = source_code.contains("macro_rules!") && source_code.contains("config_list");
    assert!(has_macro, "config_list macro should be defined using macro_rules!");
}

#[test]
fn test_my_vec_repetition_pattern() {
    let source_code = get_source_code();
    let has_repetition = source_code.contains("$($setting:expr),*") ||
                        source_code.contains("$( $setting:expr ),*") ||
                        source_code.contains("$($setting:expr),*$(,)?");
    assert!(has_repetition, "config_list macro should use repetition pattern $($setting:expr),*");
}

#[test]
fn test_my_vec_macro_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::config_list;

        let empty: Vec<i32> = config_list![];
        assert_eq!(empty, vec![], "config_list![] should create an empty vector");

        let single = config_list![42];
        assert_eq!(single, vec![42], "config_list![42] should create vector with one element");

        let multiple = config_list![1, 2, 3, 4, 5];
        assert_eq!(multiple, vec![1, 2, 3, 4, 5], "config_list![1, 2, 3, 4, 5] should create vector with multiple elements");

        let strings = config_list!["hello".to_string(), "world".to_string()];
        assert_eq!(strings, vec!["hello".to_string(), "world".to_string()], "config_list! should work with String type");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_vec_new = source_code.contains("Vec::new()");
        let has_push = source_code.contains("push");
        assert!(has_vec_new && has_push, "config_list macro should create a Vec and push elements");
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
