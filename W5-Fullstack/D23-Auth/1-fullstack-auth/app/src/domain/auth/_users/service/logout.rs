use leptos::prelude::*;

#[server(Logout, "/api/user")]
pub async fn logout() -> Result<(), ServerFnError> {
    use crate::domain::auth::auth_context::auth;

    // TODO: Get auth context, log out the user, redirect to "/"
    todo!();
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// - Mirror the login flow: get auth context, call the logout method, then redirect
// - Look up: auth(), logout_user, leptos_axum::redirect
