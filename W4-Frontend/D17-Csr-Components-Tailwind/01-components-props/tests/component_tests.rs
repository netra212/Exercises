use leptos::prelude::*;
use wasm_bindgen_test::*;

// TODO: Implement this helper function to create CounterBasic with signal and closures
// This function should return: (signal, increment_closure, decrement_closure, reset_closure)
// It should accept initial_value and step as parameters
fn create_counter_basic(
    _initial_value: i32,
    _step: i32,
) -> (RwSignal<i32>, Box<dyn Fn()>, Box<dyn Fn()>, Box<dyn Fn()>) {
    let value = RwSignal::new(999); // Wrong initial value - should use the parameter

    let increment = Box::new(|| {}); // Empty closure - needs implementation
    let decrement = Box::new(|| {}); // Empty closure - needs implementation
    let reset = Box::new(|| {}); // Empty closure - needs implementation

    (value, increment, decrement, reset)
}

// TODO: Implement this helper function to create CounterProps with signal and closures
// This function should work with default values (initial_value=10, step=5)
// It should return: (signal, increment_closure, decrement_closure, reset_closure)
fn create_counter_props(
    initial_value: Option<i32>,
    step: Option<i32>,
) -> (RwSignal<i32>, Box<dyn Fn()>, Box<dyn Fn()>, Box<dyn Fn()>) {
    let _initial = initial_value.unwrap_or(10);
    let _step_value = step.unwrap_or(5);
    let value = RwSignal::new(999); // Wrong initial value - should use the parameter

    let increment = Box::new(|| {}); // Empty closure - needs implementation
    let decrement = Box::new(|| {}); // Empty closure - needs implementation
    let reset = Box::new(|| {}); // Empty closure - needs implementation

    (value, increment, decrement, reset)
}

// ===== CounterBasic Tests =====

#[wasm_bindgen_test]
fn test_counter_basic_initial_value() {
    let (value, _, _, _) = create_counter_basic(10, 5);
    assert_eq!(value.get(), 10);
}

#[wasm_bindgen_test]
fn test_counter_basic_custom_initial_value() {
    let (value, _, _, _) = create_counter_basic(42, 3);
    assert_eq!(value.get(), 42);
}

#[wasm_bindgen_test]
fn test_counter_basic_increment_with_step() {
    let (value, increment, _, _) = create_counter_basic(10, 5);
    increment();
    assert_eq!(value.get(), 15);
}

#[wasm_bindgen_test]
fn test_counter_basic_decrement_with_step() {
    let (value, _, decrement, _) = create_counter_basic(10, 5);
    decrement();
    assert_eq!(value.get(), 5);
}

#[wasm_bindgen_test]
fn test_counter_basic_reset() {
    let (value, increment, _, reset) = create_counter_basic(10, 5);
    increment();
    increment();
    assert_eq!(value.get(), 20);
    reset();
    assert_eq!(value.get(), 10);
}

#[wasm_bindgen_test]
fn test_counter_basic_mixed_operations() {
    let (value, increment, decrement, _) = create_counter_basic(10, 5);
    increment();
    increment();
    decrement();
    assert_eq!(value.get(), 15);
}

#[wasm_bindgen_test]
fn test_counter_basic_custom_step() {
    let (value, increment, decrement, _) = create_counter_basic(0, 3);
    increment();
    assert_eq!(value.get(), 3);
    increment();
    assert_eq!(value.get(), 6);
    decrement();
    assert_eq!(value.get(), 3);
}

#[wasm_bindgen_test]
fn test_counter_basic_negative_values() {
    let (value, _, decrement, _) = create_counter_basic(10, 5);
    decrement();
    decrement();
    decrement();
    assert_eq!(value.get(), -5);
}

// ===== CounterProps Tests =====

#[wasm_bindgen_test]
fn test_counter_props_default_initial_value() {
    let (value, _, _, _) = create_counter_props(None, None);
    assert_eq!(value.get(), 10);
}

#[wasm_bindgen_test]
fn test_counter_props_custom_initial_value() {
    let (value, _, _, _) = create_counter_props(Some(20), None);
    assert_eq!(value.get(), 20);
}

#[wasm_bindgen_test]
fn test_counter_props_default_step() {
    let (value, increment, _, _) = create_counter_props(None, None);
    increment();
    assert_eq!(value.get(), 15);
}

#[wasm_bindgen_test]
fn test_counter_props_custom_step() {
    let (value, increment, _, _) = create_counter_props(Some(10), Some(7));
    increment();
    assert_eq!(value.get(), 17);
}

#[wasm_bindgen_test]
fn test_counter_props_increment() {
    let (value, increment, _, _) = create_counter_props(Some(10), Some(5));
    increment();
    assert_eq!(value.get(), 15);
}

#[wasm_bindgen_test]
fn test_counter_props_decrement() {
    let (value, _, decrement, _) = create_counter_props(Some(10), Some(5));
    decrement();
    assert_eq!(value.get(), 5);
}

#[wasm_bindgen_test]
fn test_counter_props_reset() {
    let (value, increment, _, reset) = create_counter_props(Some(10), Some(5));
    increment();
    increment();
    assert_eq!(value.get(), 20);
    reset();
    assert_eq!(value.get(), 10);
}
