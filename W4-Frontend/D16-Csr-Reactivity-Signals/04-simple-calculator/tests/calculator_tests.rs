use leptos::prelude::*;
use wasm_bindgen_test::*;

// TODO: Implement this helper function to create calculator signals and compute function
// This function should return: (first_number_signal, second_number_signal, result_signal, calculate_closure)
// Hint: Create three RwSignals starting at 0, then create a closure that calculates sum
fn create_test_calculator() -> (RwSignal<i32>, RwSignal<i32>, RwSignal<i32>, Box<dyn Fn()>) {
    let first_number = RwSignal::new(999); // Wrong initial value - should be 0
    let second_number = RwSignal::new(999); // Wrong initial value - should be 0
    let result = RwSignal::new(999); // Wrong initial value - should be 0

    let calculate = Box::new(|| {}); // Empty closure - needs to calculate sum

    (first_number, second_number, result, calculate)
}

#[wasm_bindgen_test]
fn test_calculator_initial_values() {
    let (first_number, second_number, result, _) = create_test_calculator();

    assert_eq!(first_number.get(), 0);
    assert_eq!(second_number.get(), 0);
    assert_eq!(result.get(), 0);
}

#[wasm_bindgen_test]
fn test_calculator_simple_addition() {
    let (first_number, second_number, result, calculate) = create_test_calculator();

    first_number.set(5);
    second_number.set(3);
    calculate();

    assert_eq!(result.get(), 8);
}

#[wasm_bindgen_test]
fn test_calculator_addition_with_negatives() {
    let (first_number, second_number, result, calculate) = create_test_calculator();

    first_number.set(-5);
    second_number.set(3);
    calculate();

    assert_eq!(result.get(), -2);
}

#[wasm_bindgen_test]
fn test_calculator_both_negative() {
    let (first_number, second_number, result, calculate) = create_test_calculator();

    first_number.set(-7);
    second_number.set(-3);
    calculate();

    assert_eq!(result.get(), -10);
}

#[wasm_bindgen_test]
fn test_calculator_zero_addition() {
    let (first_number, second_number, result, calculate) = create_test_calculator();

    first_number.set(0);
    second_number.set(0);
    calculate();

    assert_eq!(result.get(), 0);
}

#[wasm_bindgen_test]
fn test_calculator_large_numbers() {
    let (first_number, second_number, result, calculate) = create_test_calculator();

    first_number.set(1000);
    second_number.set(2000);
    calculate();

    assert_eq!(result.get(), 3000);
}

#[wasm_bindgen_test]
fn test_calculator_update_first_number() {
    let (first_number, second_number, result, calculate) = create_test_calculator();

    first_number.set(5);
    second_number.set(3);
    calculate();
    assert_eq!(result.get(), 8);

    first_number.set(10);
    calculate();
    assert_eq!(result.get(), 13);
}

#[wasm_bindgen_test]
fn test_calculator_update_second_number() {
    let (first_number, second_number, result, calculate) = create_test_calculator();

    first_number.set(5);
    second_number.set(3);
    calculate();
    assert_eq!(result.get(), 8);

    second_number.set(7);
    calculate();
    assert_eq!(result.get(), 12);
}

#[wasm_bindgen_test]
fn test_calculator_multiple_updates() {
    let (first_number, second_number, result, calculate) = create_test_calculator();

    for i in 1..=5 {
        first_number.set(i);
        second_number.set(i * 2);
        calculate();
        assert_eq!(result.get(), i + i * 2);
    }
}

#[wasm_bindgen_test]
fn test_calculator_overflow_safe() {
    let (first_number, second_number, result, calculate) = create_test_calculator();

    first_number.set(i32::MAX / 2);
    second_number.set(i32::MAX / 2);
    calculate();

    assert_eq!(result.get(), i32::MAX - 1);
}

#[wasm_bindgen_test]
fn test_calculator_reset_values() {
    let (first_number, second_number, result, _) = create_test_calculator();

    first_number.set(42);
    second_number.set(58);
    result.set(100);

    first_number.set(0);
    second_number.set(0);
    result.set(0);

    assert_eq!(first_number.get(), 0);
    assert_eq!(second_number.get(), 0);
    assert_eq!(result.get(), 0);
}

#[wasm_bindgen_test]
fn test_calculator_alternating_signs() {
    let (first_number, second_number, result, calculate) = create_test_calculator();

    first_number.set(10);
    second_number.set(-5);
    calculate();
    assert_eq!(result.get(), 5);

    first_number.set(-10);
    second_number.set(5);
    calculate();
    assert_eq!(result.get(), -5);
}
