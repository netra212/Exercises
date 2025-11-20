use super::{accumulate_values, create_counter, create_history_tracker};

#[test]
fn test_create_counter() {
    let mut counter = create_counter(5);

    assert_eq!(counter(), 5);
    assert_eq!(counter(), 6);
    assert_eq!(counter(), 7);
}

#[test]
fn test_create_counter_from_zero() {
    let mut counter = create_counter(0);

    assert_eq!(counter(), 0);
    assert_eq!(counter(), 1);
    assert_eq!(counter(), 2);
}

#[test]
fn test_accumulate_values() {
    let values = vec![1, 2, 3, 4, 5];
    let mut accumulator = accumulate_values(&values);

    assert_eq!(accumulator(10), 10);
    assert_eq!(accumulator(20), 30);
    assert_eq!(accumulator(5), 35);
}

#[test]
fn test_accumulate_values_empty() {
    let values: Vec<i32> = vec![];
    let mut accumulator = accumulate_values(&values);

    assert_eq!(accumulator(5), 5);
    assert_eq!(accumulator(10), 15);
}

#[test]
fn test_create_history_tracker() {
    let mut tracker = create_history_tracker();

    let history1 = tracker("first".to_string());
    assert_eq!(history1.len(), 1);
    assert_eq!(history1, vec!["first"]);

    let history2 = tracker("second".to_string());
    assert_eq!(history2.len(), 2);
    assert_eq!(history2, vec!["first", "second"]);
}
