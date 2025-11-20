use super::{apply_to_numbers, count_matching, create_greeting_closure};

#[test]
fn test_apply_to_numbers_double() {
    let numbers = vec![1, 2, 3, 4, 5];
    let result = apply_to_numbers(numbers, |x| x * 2);

    assert_eq!(result, vec![2, 4, 6, 8, 10]);
}

#[test]
fn test_apply_to_numbers_empty() {
    let numbers: Vec<i32> = vec![];
    let result = apply_to_numbers(numbers, |x| x * 2);

    assert_eq!(result, vec![]);
}

#[test]
fn test_count_matching_length() {
    let words = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
    let count = count_matching(&words, |s| s.len() > 4);

    assert_eq!(count, 2);
}

#[test]
fn test_count_matching_none() {
    let words = vec!["hi".to_string(), "no".to_string()];
    let count = count_matching(&words, |s| s.len() > 10);

    assert_eq!(count, 0);
}

#[test]
fn test_create_greeting_closure() {
    let greet = create_greeting_closure("Welcome".to_string());

    assert_eq!(greet("Alice"), "Welcome, Alice!");
    assert_eq!(greet("Bob"), "Welcome, Bob!");
}
