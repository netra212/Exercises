use wasm_bindgen_test::*;
use leptos::prelude::*;

fn create_test_counter() -> (RwSignal<i32>, Box<dyn Fn()>, Box<dyn Fn()>, Box<dyn Fn()>) {
    let value = RwSignal::new(0);

    let increment = Box::new(move || value.update(|val| *val += 1));
    let decrement = Box::new(move || value.update(|val| *val -= 1));
    let clear = Box::new(move || value.set(0));

    (value, increment, decrement, clear)
}

#[wasm_bindgen_test]
fn test_counter_initial_value() {
    let (value, _, _, _) = create_test_counter();
    assert_eq!(value.get(), 0);
}

#[wasm_bindgen_test]
fn test_counter_increment() {
    let (value, increment, _, _) = create_test_counter();
    increment();
    assert_eq!(value.get(), 1);
}

#[wasm_bindgen_test]
fn test_counter_decrement() {
    let (value, _, decrement, _) = create_test_counter();
    decrement();
    assert_eq!(value.get(), -1);
}

#[wasm_bindgen_test]
fn test_counter_clear() {
    let (value, increment, _, clear) = create_test_counter();
    increment();
    increment();
    clear();
    assert_eq!(value.get(), 0);
}

#[wasm_bindgen_test]
fn test_counter_multiple_increments() {
    let (value, increment, _, _) = create_test_counter();
    increment();
    increment();
    increment();
    assert_eq!(value.get(), 3);
}

#[wasm_bindgen_test]
fn test_counter_multiple_decrements() {
    let (value, _, decrement, _) = create_test_counter();
    decrement();
    decrement();
    assert_eq!(value.get(), -2);
}

#[wasm_bindgen_test]
fn test_counter_mixed_operations() {
    let (value, increment, decrement, _) = create_test_counter();
    increment();
    increment();
    decrement();
    increment();
    assert_eq!(value.get(), 2);
}

#[wasm_bindgen_test]
fn test_counter_clear_after_operations() {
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
fn test_counter_negative_values() {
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
fn test_counter_large_values() {
    let (value, increment, _, _) = create_test_counter();
    for _ in 0..100 {
        increment();
    }
    assert_eq!(value.get(), 100);
}
