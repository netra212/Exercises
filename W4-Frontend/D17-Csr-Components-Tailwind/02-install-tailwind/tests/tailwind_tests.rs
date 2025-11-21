use wasm_bindgen_test::*;

// TODO: Implement this helper function to return Tailwind CSS classes
// This function should return the button class string used in SimpleCounter
// Hint: The class should include Tailwind utilities for background, text, padding, and rounded corners
fn get_button_class() -> &'static str {
    "" // Wrong - should return "bg-sky-500 text-white p-2 rounded-md"
}

// TODO: Implement this helper function to return container classes
// This function should return the container class string used in SimpleCounter
// Hint: The class should include Tailwind utilities for flexbox, gap, and padding
fn get_container_class() -> &'static str {
    "" // Wrong - should return "flex gap-2 p-4"
}

// TODO: Implement this helper function to return text classes
// This function should return the text class string used in SimpleCounter
// Hint: The class should include Tailwind utilities for text size and font weight
fn get_text_class() -> &'static str {
    "" // Wrong - should return "text-2xl font-bold"
}

#[wasm_bindgen_test]
fn test_button_class_has_background() {
    let class = get_button_class();
    assert!(class.contains("bg-sky-500"), "Button class should have bg-sky-500");
}

#[wasm_bindgen_test]
fn test_button_class_has_text_color() {
    let class = get_button_class();
    assert!(class.contains("text-white"), "Button class should have text-white");
}

#[wasm_bindgen_test]
fn test_button_class_has_padding() {
    let class = get_button_class();
    assert!(class.contains("p-2"), "Button class should have p-2");
}

#[wasm_bindgen_test]
fn test_button_class_has_rounded() {
    let class = get_button_class();
    assert!(class.contains("rounded-md"), "Button class should have rounded-md");
}

#[wasm_bindgen_test]
fn test_button_class_complete() {
    let class = get_button_class();
    assert_eq!(class, "bg-sky-500 text-white p-2 rounded-md");
}

#[wasm_bindgen_test]
fn test_container_class_has_flex() {
    let class = get_container_class();
    assert!(class.contains("flex"), "Container class should have flex");
}

#[wasm_bindgen_test]
fn test_container_class_has_gap() {
    let class = get_container_class();
    assert!(class.contains("gap-2"), "Container class should have gap-2");
}

#[wasm_bindgen_test]
fn test_container_class_has_padding() {
    let class = get_container_class();
    assert!(class.contains("p-4"), "Container class should have p-4");
}

#[wasm_bindgen_test]
fn test_container_class_complete() {
    let class = get_container_class();
    assert_eq!(class, "flex gap-2 p-4");
}

#[wasm_bindgen_test]
fn test_text_class_has_size() {
    let class = get_text_class();
    assert!(class.contains("text-2xl"), "Text class should have text-2xl");
}

#[wasm_bindgen_test]
fn test_text_class_has_font_weight() {
    let class = get_text_class();
    assert!(class.contains("font-bold"), "Text class should have font-bold");
}

#[wasm_bindgen_test]
fn test_text_class_complete() {
    let class = get_text_class();
    assert_eq!(class, "text-2xl font-bold");
}
