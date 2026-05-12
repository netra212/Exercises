use leptos::prelude::*;

#[server(Login, "/api/user")]
pub async fn login(
    _user_login: String,
    _password: String,
) -> Result<(), ServerFnError> {
    use crate::common::app_state::use_app_state;
    use crate::domain::auth::_users::data::users_db::UsersDb;
    use crate::domain::auth::auth_context::auth;

    // TODO: Look up the user by email, verify the password, log them in and redirect — or return an error
    todo!();
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// - Fetch user by email with UsersDb::get_from_email; return error if None
// - Verify with pwhash::unix::verify — it returns bool, not Result
// - On success: get auth context, call login_user, redirect with leptos_axum::redirect
// - Look up: pwhash::unix::verify, auth(), auth.login_user, leptos_axum::redirect
