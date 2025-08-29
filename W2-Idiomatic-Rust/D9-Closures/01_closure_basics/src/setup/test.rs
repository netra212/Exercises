#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_apply_to_numbers_uses_map_and_collect() {
    let source_code = get_source_code();
    let has_map_collect = source_code.contains(".map(") && source_code.contains(".collect()");
    assert!(has_map_collect, "apply_to_numbers should use .map() and .collect() with iterator");
}

#[test]
fn test_apply_to_numbers_multiple_scenarios() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::apply_to_numbers;
        let numbers = vec![1, 2, 3, 4];
        let doubled = apply_to_numbers(numbers, |x| x * 2);
        assert_eq!(doubled, vec![2, 4, 6, 8]);

        let numbers2 = vec![5, 10, 15];
        let squared = apply_to_numbers(numbers2, |x| x * x);
        assert_eq!(squared, vec![25, 100, 225]);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::apply_to_numbers;
        let numbers = vec![1, 2, 3, 4];
        let doubled = apply_to_numbers(numbers, |x| x * 2);
        assert_eq!(doubled, vec![2, 4, 6, 8], "apply_to_numbers should double each number - implement the function!");

        let numbers2 = vec![5, 10, 15];
        let squared = apply_to_numbers(numbers2, |x| x * x);
        assert_eq!(squared, vec![25, 100, 225], "apply_to_numbers should work with different operations!");

        let numbers3 = vec![20, 30];
        let halved = apply_to_numbers(numbers3, |x| x / 2);
        assert_eq!(halved, vec![10, 15], "apply_to_numbers should work with division!");
    }
}

#[test]
fn test_count_matching_uses_filter_count_chain() {
    let source_code = get_source_code();
    let has_filter_count = source_code.contains(".filter(") && source_code.contains(".count()");
    assert!(has_filter_count, "count_matching should use .filter().count() chain");
}

#[test]
fn test_count_matching_multiple_predicates() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::count_matching;
        let items = vec!["hello".to_string(), "world".to_string(), "rust".to_string(), "programming".to_string()];

        let long_count = count_matching(&items, |s| s.len() > 4);
        assert_eq!(long_count, 3);

        let contains_r = count_matching(&items, |s| s.contains('r'));
        assert_eq!(contains_r, 3);

        let starts_with_p = count_matching(&items, |s| s.starts_with('p'));
        assert_eq!(starts_with_p, 1);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::count_matching;
        let items = vec!["hello".to_string(), "world".to_string(), "rust".to_string(), "programming".to_string()];

        let long_count = count_matching(&items, |s| s.len() > 4);
        assert_eq!(long_count, 3, "count_matching should count words longer than 4 chars - implement the function!");

        let contains_r = count_matching(&items, |s| s.contains('r'));
        assert_eq!(contains_r, 3, "count_matching should count words containing 'r'!");

        let starts_with_p = count_matching(&items, |s| s.starts_with('p'));
        assert_eq!(starts_with_p, 1, "count_matching should count words starting with 'p'!");

        let short_count = count_matching(&items, |s| s.len() < 5);
        assert_eq!(short_count, 1, "count_matching should work with different predicates!");
    }
}

#[test]
fn test_create_greeting_closure_captures_environment() {
    let source_code = get_source_code();
    let has_move = source_code.contains("move") && source_code.contains("format!");
    assert!(has_move, "create_greeting_closure should demonstrate environment capture with move and format!");
}

#[test]
fn test_create_greeting_closure_multiple_greetings() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::create_greeting_closure;
        let welcome_fn = create_greeting_closure("Welcome".to_string());
        assert_eq!(welcome_fn("Alice"), "Welcome, Alice!");
        assert_eq!(welcome_fn("Bob"), "Welcome, Bob!");

        let hello_fn = create_greeting_closure("Hello".to_string());
        assert_eq!(hello_fn("Rustacean"), "Hello, Rustacean!");
        assert_eq!(hello_fn("World"), "Hello, World!");

        let greetings_fn = create_greeting_closure("Greetings".to_string());
        assert_eq!(greetings_fn("Developer"), "Greetings, Developer!");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::create_greeting_closure;
        let welcome_fn = create_greeting_closure("Welcome".to_string());
        assert_eq!(welcome_fn("Alice"), "Welcome, Alice!", "create_greeting_closure should capture greeting and format with name - implement the function!");
        assert_eq!(welcome_fn("Bob"), "Welcome, Bob!", "create_greeting_closure should work for different names!");

        let hello_fn = create_greeting_closure("Hello".to_string());
        assert_eq!(hello_fn("Rustacean"), "Hello, Rustacean!", "create_greeting_closure should work with different greetings!");
        assert_eq!(hello_fn("World"), "Hello, World!", "create_greeting_closure should maintain captured greeting!");

        let greetings_fn = create_greeting_closure("Greetings".to_string());
        assert_eq!(greetings_fn("Developer"), "Greetings, Developer!", "create_greeting_closure should capture environment properly!");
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