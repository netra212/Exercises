use axum::routing::get;
use axum::Router;

use crate::app_state::AppState;
use crate::domain::actor::actor::Actor;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn actors_routes() -> Router<AppState> {
    Router::new()
        .route("/actors", get(Actor::get_all).post(Actor::create))
        .route(
            "/actors/{id}",
            get(Actor::get_by_id).patch(Actor::update).delete(Actor::delete),
        )
}
