use axum::routing::get;
use axum::Router;

use crate::app_state::AppState;
use crate::domain::genre::genre::Genre;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn genres_routes() -> Router<AppState> {
    Router::new()
        .route("/genres", get(Genre::get_all).post(Genre::create))
        .route(
            "/genres/{id}",
            get(Genre::get_by_id).patch(Genre::update).delete(Genre::delete),
        )
}
