#[cfg(feature = "solution")]
#[path = "solution.rs"]
mod solution;

#[test]
fn test_get_static_message_has_static_lifetime() {
    let source_code = get_source_code();
    let has_static = source_code.contains("'static");
    assert!(has_static, "get_static_message should return a reference with 'static lifetime");
}

#[test]
fn test_get_static_message_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::get_static_message;
        let message = get_static_message();
        assert!(!message.is_empty(), "Message should not be empty");
        assert_eq!(message, "I live for the entire program!");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::get_static_message;
        let message = get_static_message();
        assert!(!message.is_empty(), "get_static_message should return a non-empty string - implement the function!");
        assert_eq!(message, "I live for the entire program!", "get_static_message should return the correct message!");
    }
}

#[test]
fn test_print_message_accepts_static_lifetime() {
    let source_code = get_source_code();
    let has_static_param = source_code.contains("&'static str");
    assert!(has_static_param, "print_message should accept a parameter with 'static lifetime");
}

#[test]
fn test_increment_counter_uses_unsafe() {
    let source_code = get_source_code();
    let has_unsafe = source_code.contains("unsafe");
    assert!(has_unsafe, "increment_counter should use unsafe block to modify static mut variable");
}

#[test]
fn test_increment_counter_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use solution::increment_counter;
        let first = increment_counter();
        let second = increment_counter();
        assert!(second > first, "Counter should increment");
        assert_eq!(second, first + 1, "Counter should increment by 1");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::increment_counter;
        let first = increment_counter();
        let second = increment_counter();
        assert!(second > first, "increment_counter should increment the counter - implement the function!");
        assert_eq!(second, first + 1, "increment_counter should increment by 1!");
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
