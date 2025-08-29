use axum::Router;
use axum::routing::get;

use crate::app_state::AppState;
use crate::domain::xxx_todos::todo::Todo;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn todos_routes() -> Router<AppState> {
    Router::new().route("/todos", get(Todo::get_all))
}
