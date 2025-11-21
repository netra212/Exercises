use leptos::prelude::*;
use w4_d18_routing_param::routing::page_home::PageHome;
use w4_d18_routing_param::utils::param::PARAM;
use wasm_bindgen_test::*;

// ============================================================
// Helper Functions
// ============================================================

fn assert_contains_text<F, IV>(component: F, expected_text: &str)
where
    F: Fn() -> IV,
    IV: IntoView,
{
    let owner = Owner::new();
    owner.with(|| {
        let view = component().into_view();
        let html = view.to_html();

        assert!(
            html.contains(expected_text),
            "Component should contain '{}' but rendered: {}",
            expected_text,
            html
        );
    });
}

// ============================================================
// Page Component Content Tests
// ============================================================

#[wasm_bindgen_test]
fn test_page_home_contains_correct_content() {
    assert_contains_text(PageHome, "Home Page");
}

// ============================================================
// Parameter Constants Tests
// ============================================================

#[wasm_bindgen_test]
fn test_param_name_constant_has_correct_value() {
    assert_eq!(PARAM::NAME, "name", "PARAM::NAME should be 'name'");
}

#[wasm_bindgen_test]
fn test_param_id_constant_has_correct_value() {
    assert_eq!(PARAM::ID, "id", "PARAM::ID should be 'id'");
}
