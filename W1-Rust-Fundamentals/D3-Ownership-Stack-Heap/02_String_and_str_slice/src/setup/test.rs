#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_create_book_title() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::create_book_title;
        let title = create_book_title();
        assert!(!title.is_empty());
    }

    let source_code = get_source_code();
    let uses_array_index = source_code.contains("BOOK_TITLES[") || source_code.contains("AUTHORS[");
    let returns_literal = source_code.contains("\"") && !source_code.contains("\"\"");
    assert!(uses_array_index || returns_literal, "create_book_title should return a string literal or use the provided constants");
}

#[test]
fn test_build_author_name() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::build_author_name;
        let author = build_author_name();
        assert!(author.len() > 5);
    }

    let source_code = get_source_code();
    let uses_string_from = source_code.contains("String::from(");
    let uses_push_str = source_code.contains(".push_str(");
    assert!(uses_string_from && uses_push_str, "build_author_name should use String::from() and .push_str() methods");
}

#[test]
fn test_convert_to_string_slice() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::convert_to_string_slice;
        let result = convert_to_string_slice("test".to_string());
        assert_eq!(result, "test");
    }

    let source_code = get_source_code();
    let uses_reference = source_code.contains("&book") || source_code.contains("&");
    let uses_to_string = source_code.contains(".to_string()");
    assert!(uses_reference && uses_to_string, "convert_to_string_slice should use string borrowing (&) and .to_string() conversion");
}

#[test]
fn test_combine_title_and_author() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::combine_title_and_author;
        let result = combine_title_and_author("Book", "Author");
        assert!(result.contains("Book") && result.contains("Author"));
    }

    let source_code = get_source_code();
    let uses_format = source_code.contains("format!(");
    let uses_interpolation = source_code.contains("{}");
    assert!(uses_format && uses_interpolation, "combine_title_and_author should use format! macro with string interpolation");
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