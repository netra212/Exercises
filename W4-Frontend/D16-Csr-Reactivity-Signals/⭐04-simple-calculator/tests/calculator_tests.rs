use leptos::prelude::*;
use wasm_bindgen_test::*;

#[wasm_bindgen_test]
fn test_calculator_initial_values() {
    let first_number = RwSignal::new(0);
    let second_number = RwSignal::new(0);
    let result = RwSignal::new(0);

    assert_eq!(first_number.get(), 0);
    assert_eq!(second_number.get(), 0);
    assert_eq!(result.get(), 0);
}

#[wasm_bindgen_test]
fn test_calculator_simple_addition() {
    let first_number = RwSignal::new(0);
    let second_number = RwSignal::new(0);
    let result = RwSignal::new(0);

    first_number.set(5);
    second_number.set(3);
    let sum = first_number.get() + second_number.get();
    result.set(sum);

    assert_eq!(result.get(), 8);
}

#[wasm_bindgen_test]
fn test_calculator_addition_with_negatives() {
    let first_number = RwSignal::new(0);
    let second_number = RwSignal::new(0);
    let result = RwSignal::new(0);

    first_number.set(-5);
    second_number.set(3);
    let sum = first_number.get() + second_number.get();
    result.set(sum);

    assert_eq!(result.get(), -2);
}

#[wasm_bindgen_test]
fn test_calculator_both_negative() {
    let first_number = RwSignal::new(0);
    let second_number = RwSignal::new(0);
    let result = RwSignal::new(0);

    first_number.set(-7);
    second_number.set(-3);
    let sum = first_number.get() + second_number.get();
    result.set(sum);

    assert_eq!(result.get(), -10);
}

#[wasm_bindgen_test]
fn test_calculator_zero_addition() {
    let first_number = RwSignal::new(0);
    let second_number = RwSignal::new(0);
    let result = RwSignal::new(0);

    first_number.set(0);
    second_number.set(0);
    let sum = first_number.get() + second_number.get();
    result.set(sum);

    assert_eq!(result.get(), 0);
}

#[wasm_bindgen_test]
fn test_calculator_large_numbers() {
    let first_number = RwSignal::new(0);
    let second_number = RwSignal::new(0);
    let result = RwSignal::new(0);

    first_number.set(1000);
    second_number.set(2000);
    let sum = first_number.get() + second_number.get();
    result.set(sum);

    assert_eq!(result.get(), 3000);
}

#[wasm_bindgen_test]
fn test_calculator_update_first_number() {
    let first_number = RwSignal::new(5);
    let second_number = RwSignal::new(3);
    let result = RwSignal::new(0);

    let sum = first_number.get() + second_number.get();
    result.set(sum);
    assert_eq!(result.get(), 8);

    first_number.set(10);
    let sum = first_number.get() + second_number.get();
    result.set(sum);
    assert_eq!(result.get(), 13);
}

#[wasm_bindgen_test]
fn test_calculator_update_second_number() {
    let first_number = RwSignal::new(5);
    let second_number = RwSignal::new(3);
    let result = RwSignal::new(0);

    let sum = first_number.get() + second_number.get();
    result.set(sum);
    assert_eq!(result.get(), 8);

    second_number.set(7);
    let sum = first_number.get() + second_number.get();
    result.set(sum);
    assert_eq!(result.get(), 12);
}

#[wasm_bindgen_test]
fn test_calculator_multiple_updates() {
    let first_number = RwSignal::new(1);
    let second_number = RwSignal::new(1);
    let result = RwSignal::new(0);

    for i in 1..=5 {
        first_number.set(i);
        second_number.set(i * 2);
        let sum = first_number.get() + second_number.get();
        result.set(sum);
        assert_eq!(result.get(), i + i * 2);
    }
}

#[wasm_bindgen_test]
fn test_calculator_overflow_safe() {
    let first_number = RwSignal::new(0);
    let second_number = RwSignal::new(0);
    let result = RwSignal::new(0);

    first_number.set(i32::MAX / 2);
    second_number.set(i32::MAX / 2);
    let sum = first_number.get() + second_number.get();
    result.set(sum);

    assert_eq!(result.get(), i32::MAX - 1);
}

#[wasm_bindgen_test]
fn test_calculator_reset_values() {
    let first_number = RwSignal::new(42);
    let second_number = RwSignal::new(58);
    let result = RwSignal::new(100);

    first_number.set(0);
    second_number.set(0);
    result.set(0);

    assert_eq!(first_number.get(), 0);
    assert_eq!(second_number.get(), 0);
    assert_eq!(result.get(), 0);
}

#[wasm_bindgen_test]
fn test_calculator_alternating_signs() {
    let first_number = RwSignal::new(0);
    let second_number = RwSignal::new(0);
    let result = RwSignal::new(0);

    first_number.set(10);
    second_number.set(-5);
    let sum = first_number.get() + second_number.get();
    result.set(sum);
    assert_eq!(result.get(), 5);

    first_number.set(-10);
    second_number.set(5);
    let sum = first_number.get() + second_number.get();
    result.set(sum);
    assert_eq!(result.get(), -5);
}
