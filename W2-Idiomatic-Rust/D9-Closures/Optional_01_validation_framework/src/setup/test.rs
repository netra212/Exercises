#[cfg(feature = "solution")]
#[path = "solution_calculator.rs"]
mod solution_calculator;

#[cfg(feature = "solution")]
use solution_calculator::{apply_operation, apply_to_each, filter_numbers};

#[cfg(not(feature = "solution"))]
use crate::calculator::{apply_operation, apply_to_each, filter_numbers};

// === Apply Operation Tests ===

#[test]
fn test_apply_operation_add() {
    let result = apply_operation(5, 3, |a, b| a + b);
    assert_eq!(result, 8);
}

#[test]
fn test_apply_operation_multiply() {
    let result = apply_operation(4, 7, |a, b| a * b);
    assert_eq!(result, 28);
}

// === Apply To Each Tests ===

#[test]
fn test_apply_to_each_double() {
    let numbers = vec![1, 2, 3, 4];
    let result = apply_to_each(numbers, |n| n * 2);
    assert_eq!(result, vec![2, 4, 6, 8]);
}

#[test]
fn test_apply_to_each_square() {
    let numbers = vec![2, 3, 4];
    let result = apply_to_each(numbers, |n| n * n);
    assert_eq!(result, vec![4, 9, 16]);
}

// === Filter Numbers Tests ===

#[test]
fn test_filter_numbers_even() {
    let numbers = vec![1, 2, 3, 4, 5, 6];
    let result = filter_numbers(numbers, |n| n % 2 == 0);
    assert_eq!(result, vec![2, 4, 6]);
}

#[test]
fn test_filter_numbers_positive() {
    let numbers = vec![-5, -2, 0, 3, 8];
    let result = filter_numbers(numbers, |n| *n > 0);
    assert_eq!(result, vec![3, 8]);
}
