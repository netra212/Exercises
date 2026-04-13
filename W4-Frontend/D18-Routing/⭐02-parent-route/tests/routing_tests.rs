use leptos::prelude::*;
use w4_d18_routing_parent_route::domain::user::routing::user_profile_page::UserProfilePage;
use w4_d18_routing_parent_route::routing::page_home::PageHome;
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
fn test_user_profile_page_contains_correct_content() {
    assert_contains_text(UserProfilePage, "User Profile Page");
}

// ============================================================
// Component Creation Tests
// ============================================================

#[wasm_bindgen_test]
fn test_page_components_are_valid() {
    // Page components should be creatable without errors
    let _home = PageHome();
    let _profile = UserProfilePage();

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
    let _profile = UserProfilePage();

    // If compilation succeeds and we reach here, all components implement IntoView
    assert!(true);
}
