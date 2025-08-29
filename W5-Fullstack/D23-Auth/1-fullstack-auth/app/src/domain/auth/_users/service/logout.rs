use leptos::prelude::*;

#[server(Logout, "/api/user")]
pub async fn logout() -> Result<(), ServerFnError> {
    use crate::domain::auth::auth_context::auth;

    // TODO: Get auth context using auth()?
    // TODO: Call auth.logout_user() to logout the user
    // TODO: Redirect to "/" using leptos_axum::redirect
    // TODO: Return Ok(())
    todo!();
}
