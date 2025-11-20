use super::{apply_multiple_times, create_formatter, find_items_containing, repeat_message};

#[test]
fn test_repeat_message() {
    let result = repeat_message("Hello", 3);

    assert_eq!(result.len(), 3);
    assert_eq!(result, vec!["Hello", "Hello", "Hello"]);
}

#[test]
fn test_repeat_message_zero() {
    let result = repeat_message("Test", 0);

    assert_eq!(result.len(), 0);
    assert_eq!(result, Vec::<String>::new());
}

#[test]
fn test_find_items_containing() {
    let items = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
    let result = find_items_containing(&items, "l");

    assert_eq!(result.len(), 2);
    assert!(result.contains(&"hello".to_string()));
    assert!(result.contains(&"world".to_string()));
}

#[test]
fn test_create_formatter() {
    let formatter = create_formatter("INFO");

    assert_eq!(formatter("System ready"), "INFO: System ready");
}

#[test]
fn test_apply_multiple_times() {
    let result = apply_multiple_times(2, |x| x * 2, 3);

    assert_eq!(result, 16);
}

#[test]
fn test_apply_multiple_times_zero() {
    let result = apply_multiple_times(10, |x| x * 2, 0);

    assert_eq!(result, 10);
}
