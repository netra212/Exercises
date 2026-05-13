use leptos::prelude::*;

use crate::domain::auth::_users::data::user::User;

#[server(GetUser, "/api/user")]
pub async fn get_user() -> Result<Option<User>, ServerFnError> {
    use crate::domain::auth::auth_context::auth;

    // TODO: Get auth context and return the current user from it
    Ok(None)
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// - Call auth()? to get the auth context, then access current_user from it
// - Look up: auth(), AuthContext, current_user field
