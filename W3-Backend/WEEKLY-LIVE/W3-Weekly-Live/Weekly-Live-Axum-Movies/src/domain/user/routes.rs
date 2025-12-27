use axum::routing::get;
use axum::Router;

use crate::app_state::AppState;
use crate::domain::user::user::User;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn users_routes() -> Router<AppState> {
    Router::new()
        .route("/users", get(User::get_all).post(User::create))
        .route(
            "/users/{id}",
            get(User::get_by_id).patch(User::update).delete(User::delete),
        )
}
