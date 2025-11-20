use leptos::prelude::*;
use wasm_bindgen_test::*;

// TODO: Implement this helper function to create a counter with base signal and derived closures
// This function should return: (count_signal, double_closure, square_closure, is_even_closure, increment_action, decrement_action, clear_action)
// Hint: Create a RwSignal starting at 0, then create three derived closures and three action closures
fn create_test_signals() -> (
    RwSignal<i32>,
    Box<dyn Fn() -> i32>,
    Box<dyn Fn() -> i32>,
    Box<dyn Fn() -> bool>,
    Box<dyn Fn()>,
    Box<dyn Fn()>,
    Box<dyn Fn()>,
) {
    let count = RwSignal::new(999); // Wrong initial value - should be 0

    let double = Box::new(|| 0); // Empty closure - should return count * 2
    let square = Box::new(|| 0); // Empty closure - should return count * count
    let is_even = Box::new(|| false); // Empty closure - should return count % 2 == 0

    let increment = Box::new(|| {}); // Empty closure - needs implementation
    let decrement = Box::new(|| {}); // Empty closure - needs implementation
    let clear = Box::new(|| {}); // Empty closure - needs implementation

    (count, double, square, is_even, increment, decrement, clear)
}

#[wasm_bindgen_test]
fn test_base_signal_initial_value() {
    let (count, _, _, _, _, _, _) = create_test_signals();
    assert_eq!(count.get(), 0);
}

#[wasm_bindgen_test]
fn test_base_signal_increment() {
    let (count, _, _, _, increment, _, _) = create_test_signals();
    increment();
    assert_eq!(count.get(), 1);
}

#[wasm_bindgen_test]
fn test_base_signal_decrement() {
    let (count, _, _, _, _, decrement, _) = create_test_signals();
    decrement();
    assert_eq!(count.get(), -1);
}

#[wasm_bindgen_test]
fn test_base_signal_clear() {
    let (count, _, _, _, increment, _, clear) = create_test_signals();
    increment();
    increment();
    clear();
    assert_eq!(count.get(), 0);
}

#[wasm_bindgen_test]
fn test_derived_signal_double() {
    let (count, double, _, _, _, _, _) = create_test_signals();

    count.set(5);
    assert_eq!(double(), 10);

    count.set(7);
    assert_eq!(double(), 14);

    count.set(-3);
    assert_eq!(double(), -6);
}

#[wasm_bindgen_test]
fn test_derived_signal_square() {
    let (count, _, square, _, _, _, _) = create_test_signals();

    count.set(4);
    assert_eq!(square(), 16);

    count.set(5);
    assert_eq!(square(), 25);

    count.set(-3);
    assert_eq!(square(), 9);

    count.set(0);
    assert_eq!(square(), 0);
}

#[wasm_bindgen_test]
fn test_derived_signal_is_even() {
    let (count, _, _, is_even, _, _, _) = create_test_signals();

    assert_eq!(is_even(), true); // 0 is even

    count.set(1);
    assert_eq!(is_even(), false);

    count.set(2);
    assert_eq!(is_even(), true);

    count.set(-3);
    assert_eq!(is_even(), false);

    count.set(-4);
    assert_eq!(is_even(), true);
}

#[wasm_bindgen_test]
fn test_all_derived_signals_together() {
    let (count, double, square, is_even, increment, _, _) = create_test_signals();

    count.set(3);
    assert_eq!(count.get(), 3);
    assert_eq!(double(), 6);
    assert_eq!(square(), 9);
    assert_eq!(is_even(), false);

    increment(); // 4
    assert_eq!(count.get(), 4);
    assert_eq!(double(), 8);
    assert_eq!(square(), 16);
    assert_eq!(is_even(), true);
}

#[wasm_bindgen_test]
fn test_derived_signals_with_negative_values() {
    let (count, double, square, is_even, _, _, _) = create_test_signals();

    count.set(-5);
    assert_eq!(double(), -10);
    assert_eq!(square(), 25);
    assert_eq!(is_even(), false);

    count.set(-6);
    assert_eq!(double(), -12);
    assert_eq!(square(), 36);
    assert_eq!(is_even(), true);
}

#[wasm_bindgen_test]
fn test_derived_signals_with_zero() {
    let (count, double, square, is_even, _, _, _) = create_test_signals();

    assert_eq!(double(), 0);
    assert_eq!(square(), 0);
    assert_eq!(is_even(), true);
}

#[wasm_bindgen_test]
fn test_derived_signals_multiple_updates() {
    let (count, double, _, _, _, _, _) = create_test_signals();

    for i in 1..=10 {
        count.set(i);
        assert_eq!(double(), i * 2);
    }
}

#[wasm_bindgen_test]
fn test_derived_signals_complex_operations() {
    let (count, double, square, _, increment, decrement, clear) = create_test_signals();

    count.set(2);
    increment();
    increment();
    increment(); // 5
    assert_eq!(double(), 10);
    assert_eq!(square(), 25);

    decrement();
    decrement(); // 3
    assert_eq!(double(), 6);
    assert_eq!(square(), 9);

    clear();
    assert_eq!(double(), 0);
    assert_eq!(square(), 0);
}
