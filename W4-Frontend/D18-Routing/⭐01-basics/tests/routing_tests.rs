use leptos::prelude::*;
use w4_d18_routing_basics::routing::page_home::PageHome;
use w4_d18_routing_basics::routing::page_user::PageUser;
use w4_d18_routing_basics::routing::page_with_path::PageWithPath;
use w4_d18_routing_basics::routing::page_with_static_segment::PageWithStaticSegment;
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

#[wasm_bindgen_test]
fn test_page_user_contains_correct_content() {
    assert_contains_text(PageUser, "Page User");
}

#[wasm_bindgen_test]
fn test_page_with_path_contains_correct_content() {
    assert_contains_text(PageWithPath, "Page with path!");
}

#[wasm_bindgen_test]
fn test_page_with_static_segment_contains_correct_content() {
    assert_contains_text(PageWithStaticSegment, "Page With Static Segment");
}

// ============================================================
// Component Creation Tests
// ============================================================

#[wasm_bindgen_test]
fn test_all_page_components_are_valid() {
    // All components should be creatable without errors
    let _home = PageHome();
    let _user = PageUser();
    let _path = PageWithPath();
    let _segment = PageWithStaticSegment();

    // If we reach here, all components are valid
    assert!(true);
}

// ============================================================
// Component Behavior Tests
// ============================================================

#[wasm_bindgen_test]
fn test_page_components_implement_into_view() {
    // Each component should implement IntoView trait
    // We test this by calling the component functions which return impl IntoView
    let _home = PageHome();
    let _user = PageUser();
    let _path = PageWithPath();
    let _segment = PageWithStaticSegment();

    // If compilation succeeds and we reach here, all components implement IntoView
    assert!(true);
}
