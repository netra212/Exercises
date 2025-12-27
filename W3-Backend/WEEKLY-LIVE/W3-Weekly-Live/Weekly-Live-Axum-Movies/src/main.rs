#![forbid(clippy::unwrap_used)]

use axum::Router;

mod app_state;
mod domain;
mod utils;

use crate::app_state::AppState;
use crate::domain::actor::routes::actors_routes;
use crate::domain::book::routes::books_routes;
use crate::domain::genre::routes::genres_routes;
use crate::domain::movie::routes::movies_routes;
use crate::domain::review::routes::reviews_routes;
use crate::domain::user::routes::users_routes;
use crate::utils::setup_tracing::setup_tracing;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


const PORT_8000: &str = "127.0.0.1:8000";

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    setup_tracing();

    let app_state = AppState::init().await.expect("Failed to initialize database");

    let app = Router::new()
        .merge(actors_routes())
        .merge(books_routes())
        .merge(genres_routes())
        .merge(movies_routes())
        .merge(reviews_routes())
        .merge(users_routes())
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind(PORT_8000)
        .await
        .expect("Failed to bind to address");

    tracing::debug!(
        "listening on {}",
        listener.local_addr().expect("Failed to get local address")
    );

    axum::serve(listener, app).await.expect("Failed to start server");
}
