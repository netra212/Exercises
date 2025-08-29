#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_add_concepts_uses_push_method() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_push = source_code.contains(".push(");
        assert!(has_push, "add_programming_concepts should use .push() method to add elements");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .push()
        let source_code = get_source_code();
        let has_push = source_code.contains(".push(");
        assert!(has_push, "add_programming_concepts should use .push() method to add elements");
    }
}

#[test]
fn test_add_concepts_uses_string_conversions() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_string_from = source_code.contains("String::from(") || source_code.contains(".into()") || source_code.contains(".to_owned()");
        assert!(has_string_from, "add_programming_concepts should use string conversion methods like String::from(), .into(), or .to_owned()");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement string conversions
        let source_code = get_source_code();
        // Look for actual usage, not in comments - check for patterns like variables followed by conversion methods
        let has_string_from = (source_code.contains("String::from(\"") || source_code.contains("String::from(&")) ||
                              (source_code.contains("\".into()") || source_code.contains(".into()") && source_code.contains("push")) ||
                              (source_code.contains("\".to_owned()") || source_code.contains(".to_owned()") && source_code.contains("push"));
        assert!(has_string_from, "add_programming_concepts should use string conversion methods like String::from(), .into(), or .to_owned()");
    }
}

#[test]
fn test_create_languages_uses_vec_macro() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_vec_macro = source_code.contains("vec![") && source_code.contains(".to_string()");
        assert!(has_vec_macro, "create_languages_vector should use vec! macro with .to_string() conversion");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement vec! macro
        let source_code = get_source_code();
        let has_vec_macro = source_code.contains("vec![") && source_code.contains(".to_string()");
        assert!(has_vec_macro, "create_languages_vector should use vec! macro with .to_string() conversion");
    }
}

#[test]
fn test_combine_vectors_uses_extend_or_similar() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_combine_method = source_code.contains(".extend(") || source_code.contains(".append(") || source_code.contains(".into_iter().chain(");
        assert!(has_combine_method, "combine_vectors should use .extend(), .append(), or chain methods to combine vectors");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        // Student version - test should fail until they implement .extend() or similar
        let source_code = get_source_code();
        let has_combine_method = source_code.contains(".extend(") || source_code.contains(".append(") || source_code.contains(".into_iter().chain(");
        assert!(has_combine_method, "combine_vectors should use .extend(), .append(), or chain methods to combine vectors");
    }
}

#[test]
fn test_functions_return_correct_data() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::{add_programming_concepts, create_languages_vector, combine_vectors};

        let concepts = add_programming_concepts(Vec::new());
        assert_eq!(concepts.len(), 3);
        assert!(concepts.contains(&"variables".to_string()));

        let languages = create_languages_vector();
        assert_eq!(languages.len(), 3);
        assert!(languages.contains(&"Rust".to_string()));

        let combined = combine_vectors(concepts, languages);
        assert_eq!(combined.len(), 6);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::{add_programming_concepts, create_languages_vector, combine_vectors};

        let concepts = add_programming_concepts(Vec::new());
        assert_eq!(concepts.len(), 3, "add_programming_concepts should add 3 concepts");
        assert!(concepts.contains(&"variables".to_string()), "add_programming_concepts should include 'variables'");
        assert!(concepts.contains(&"functions".to_string()), "add_programming_concepts should include 'functions'");
        assert!(concepts.contains(&"structs".to_string()), "add_programming_concepts should include 'structs'");

        let languages = create_languages_vector();
        assert_eq!(languages.len(), 3, "create_languages_vector should return 3 languages");
        assert!(languages.contains(&"Rust".to_string()), "create_languages_vector should include 'Rust'");
        assert!(languages.contains(&"Python".to_string()), "create_languages_vector should include 'Python'");
        assert!(languages.contains(&"JavaScript".to_string()), "create_languages_vector should include 'JavaScript'");

        let combined = combine_vectors(concepts, languages);
        assert_eq!(combined.len(), 6, "combine_vectors should combine both vectors (6 total elements)");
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