use leptos::prelude::*;
use wasm_bindgen_test::*;

fn create_test_counter() -> (RwSignal<i32>, Box<dyn Fn()>, Box<dyn Fn()>, Box<dyn Fn()>) {
    let value = RwSignal::new(0);

    let increment = Box::new(move || value.update(|val| *val += 1));
    let decrement = Box::new(move || value.update(|val| *val -= 1));
    let clear = Box::new(move || value.set(0));

    (value, increment, decrement, clear)
}

#[wasm_bindgen_test]
fn test_rw_signal_initial_value() {
    let (value, _, _, _) = create_test_counter();
    assert_eq!(value.get(), 0);
}

#[wasm_bindgen_test]
fn test_rw_signal_increment() {
    let (value, increment, _, _) = create_test_counter();
    increment();
    assert_eq!(value.get(), 1);
}

#[wasm_bindgen_test]
fn test_rw_signal_decrement() {
    let (value, _, decrement, _) = create_test_counter();
    decrement();
    assert_eq!(value.get(), -1);
}

#[wasm_bindgen_test]
fn test_rw_signal_clear() {
    let (value, increment, _, clear) = create_test_counter();
    increment();
    increment();
    clear();
    assert_eq!(value.get(), 0);
}

#[wasm_bindgen_test]
fn test_rw_signal_multiple_increments() {
    let (value, increment, _, _) = create_test_counter();
    increment();
    increment();
    increment();
    assert_eq!(value.get(), 3);
}

#[wasm_bindgen_test]
fn test_rw_signal_multiple_decrements() {
    let (value, _, decrement, _) = create_test_counter();
    decrement();
    decrement();
    assert_eq!(value.get(), -2);
}

#[wasm_bindgen_test]
fn test_rw_signal_mixed_operations() {
    let (value, increment, decrement, _) = create_test_counter();
    increment();
    increment();
    decrement();
    increment();
    assert_eq!(value.get(), 2);
}

#[wasm_bindgen_test]
fn test_rw_signal_clear_after_operations() {
    let (value, increment, decrement, clear) = create_test_counter();
    increment();
    increment();
    increment();
    increment();
    increment();
    decrement();
    decrement();
    assert_eq!(value.get(), 3);
    clear();
    assert_eq!(value.get(), 0);
}

#[wasm_bindgen_test]
fn test_rw_signal_negative_values() {
    let (value, increment, decrement, _) = create_test_counter();
    decrement();
    decrement();
    decrement();
    decrement();
    decrement();
    assert_eq!(value.get(), -5);
    increment();
    increment();
    increment();
    assert_eq!(value.get(), -2);
}

#[wasm_bindgen_test]
fn test_rw_signal_large_values() {
    let (value, increment, _, _) = create_test_counter();
    for _ in 0..100 {
        increment();
    }
    assert_eq!(value.get(), 100);
}

#[wasm_bindgen_test]
fn test_rw_signal_get_and_set() {
    let (value, _, _, clear) = create_test_counter();

    // Start at 0
    assert_eq!(value.get(), 0);

    // Set to different values using the signal directly
    value.set(20);
    assert_eq!(value.get(), 20);

    value.set(-5);
    assert_eq!(value.get(), -5);

    // Use clear to reset
    clear();
    assert_eq!(value.get(), 0);
}

#[wasm_bindgen_test]
fn test_rw_signal_update_with_current_value() {
    let (value, _, _, _) = create_test_counter();

    // Set initial value
    value.set(5);
    assert_eq!(value.get(), 5);

    // Double the current value
    value.update(|val| *val *= 2);
    assert_eq!(value.get(), 10);

    // Add current value to itself
    value.update(|val| *val += *val);
    assert_eq!(value.get(), 20);
}
