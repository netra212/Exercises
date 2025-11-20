use super::{find_longest_word, get_max_value, safe_reference_access};

#[test]
fn test_find_longest_word() {
    let words = vec!["hello", "rust", "programming", "world"];
    let longest = find_longest_word(words);

    assert_eq!(longest, "programming");
}

#[test]
fn test_find_longest_word_single() {
    let words = vec!["single"];
    let longest = find_longest_word(words);

    assert_eq!(longest, "single");
}

#[test]
fn test_get_max_value() {
    let numbers = [10, 42, 7, 99, 15];
    let max_val = get_max_value(&numbers);

    assert_eq!(*max_val, 99);
}

#[test]
fn test_get_max_value_single() {
    let numbers = [42];
    let max_val = get_max_value(&numbers);

    assert_eq!(*max_val, 42);
}

#[test]
fn test_safe_reference_access() {
    let data = vec!["first".to_string(), "second".to_string()];
    let first = safe_reference_access(data);

    assert_eq!(first, Some("first".to_string()));
}

#[test]
fn test_safe_reference_access_empty() {
    let data: Vec<String> = vec![];
    let first = safe_reference_access(data);

    assert_eq!(first, None);
}
