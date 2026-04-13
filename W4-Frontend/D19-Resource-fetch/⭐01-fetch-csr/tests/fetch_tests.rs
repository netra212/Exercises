use leptos::prelude::*;
use w4_d19_resource_fetch_csr::domain::cat::my_cat::CatError;
use w4_d19_resource_fetch_csr::routing::page_home::PageHome;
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
// Page Component Tests
// ============================================================

#[wasm_bindgen_test]
fn test_page_home_contains_correct_content() {
    assert_contains_text(PageHome, "Home Page");
}

// ============================================================
// CatError Tests
// ============================================================

#[wasm_bindgen_test]
fn test_cat_error_message() {
    let error = CatError::NonZeroCats;
    assert_eq!(
        error.to_string(),
        "Please request more than zero cats.",
        "CatError::NonZeroCats should have the correct error message"
    );
}
