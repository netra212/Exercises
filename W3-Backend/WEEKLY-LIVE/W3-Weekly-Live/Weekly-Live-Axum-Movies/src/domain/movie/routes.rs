use axum::routing::{delete, get};
use axum::Router;

use crate::app_state::AppState;
use crate::domain::movie::movie::Movie;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn movies_routes() -> Router<AppState> {
    Router::new()
        .route("/movies", get(Movie::get_all).post(Movie::create))
        .route(
            "/movies/{id}",
            get(Movie::get_by_id).patch(Movie::update).delete(Movie::delete),
        )
        .route(
            "/movies/{movie_id}/actors",
            get(Movie::get_actors).post(Movie::add_actor),
        )
        .route(
            "/movies/{movie_id}/actors/{actor_id}",
            delete(Movie::remove_actor),
        )
}
