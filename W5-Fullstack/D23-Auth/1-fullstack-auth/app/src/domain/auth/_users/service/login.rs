use leptos::prelude::*;

#[server(Login, "/api/user")]
pub async fn login(
    _user_login: String,
    _password: String,
) -> Result<(), ServerFnError> {
    use crate::common::app_state::use_app_state;
    use crate::domain::auth::_users::data::users_db::UsersDb;
    use crate::domain::auth::auth_context::auth;

    // TODO: Get app_state using use_app_state()?

    // TODO: Get user from database using UsersDb::get_from_email(user_login, &app_state.pool).await
    // TODO: Use match to handle Some(user) and None cases
    // TODO: Return ServerFnError if user doesn't exist

    // TODO: Verify password using pwhash::unix::verify(password, user.password.as_str())
    // TODO: If password matches:
    //   - Get auth context using auth()?
    //   - Call auth.login_user(user.unid)
    //   - Redirect to "/" using leptos_axum::redirect
    //   - Return Ok(())
    // TODO: If password doesn't match, return ServerFnError
    todo!();
}
