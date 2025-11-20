use super::{extract_safe_data, get_persistent_reference, safe_string_operations};

#[test]
fn test_extract_safe_data() {
    let input_data = vec!["hello".to_string(), "world".to_string(), "rust".to_string()];
    let safe_data = extract_safe_data(input_data);

    assert_eq!(safe_data.len(), 3);
    assert_eq!(safe_data[0], "hello");
    assert_eq!(safe_data[1], "world");
    assert_eq!(safe_data[2], "rust");
}

#[test]
fn test_extract_safe_data_empty() {
    let input_data: Vec<String> = vec![];
    let safe_data = extract_safe_data(input_data);

    assert_eq!(safe_data.len(), 0);
}

#[test]
fn test_safe_string_operations() {
    let base = "Hello".to_string();
    let suffix = " World!".to_string();
    let combined = safe_string_operations(base, suffix);

    assert_eq!(combined, "Hello World!");
}

#[test]
fn test_safe_string_operations_empty() {
    let base = "".to_string();
    let suffix = "Test".to_string();
    let combined = safe_string_operations(base, suffix);

    assert_eq!(combined, "Test");
}

#[test]
fn test_get_persistent_reference() {
    let numbers = [1, 2, 3, 4, 5];
    let persistent_val = get_persistent_reference(&numbers);

    assert_eq!(persistent_val, Some(5));
}

#[test]
fn test_get_persistent_reference_empty() {
    let numbers: [i32; 0] = [];
    let persistent_val = get_persistent_reference(&numbers);

    assert_eq!(persistent_val, None);
}
