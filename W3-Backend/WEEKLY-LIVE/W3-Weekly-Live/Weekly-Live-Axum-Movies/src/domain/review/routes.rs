use axum::routing::get;
use axum::Router;

use crate::app_state::AppState;
use crate::domain::review::review::Review;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn reviews_routes() -> Router<AppState> {
    Router::new()
        .route("/reviews", get(Review::get_all).post(Review::create))
        .route(
            "/reviews/{id}",
            get(Review::get_by_id).patch(Review::update).delete(Review::delete),
        )
        .route("/movies/{movie_id}/reviews", get(Review::get_by_movie))
}
