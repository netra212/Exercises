use axum::Router;
use axum::routing::{get, post};

use crate::app_state::AppState;
use crate::domain::auth::auth::Auth;

/* ========================================================== */
/*                        🦀 AUTH 🦀                          */
/* ========================================================== */

pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/signup", get(Auth::signup_form).post(Auth::signup))
        .route("/login", get(Auth::login_form).post(Auth::login))
        .route("/logout", post(Auth::logout))
}
