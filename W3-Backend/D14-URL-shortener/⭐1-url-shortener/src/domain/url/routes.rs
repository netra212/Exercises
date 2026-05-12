use axum::Router;
use axum::routing::{get, post};

use crate::app_state::AppState;
use crate::domain::url::url::Url;

pub fn url_routes() -> Router<AppState> {
    Router::new()
        .route("/shorten", post(Url::create_short_url))
        .route("/{short_code}", get(Url::redirect_to_url))
        .route("/stats/{short_code}", get(Url::get_url_stats))
}
