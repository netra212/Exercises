use axum::{Router, middleware};

mod app_state;
mod common;
mod domain;
mod session;
mod utils;

use crate::app_state::AppState;
use crate::domain::auth::auth_middlewares::{authenticate, required_authentication};
use crate::domain::auth::routes::auth_routes;
use crate::domain::xxx_books::routes::books_routes;
use crate::domain::xxx_todos::routes::todos_routes;
use crate::session::Session;
use crate::utils::setup_tracing::setup_tracing;

const ADDR: &str = "127.0.0.1:8000";

#[tokio::main]
async fn main() {
    setup_tracing();

    let app_state = AppState::init().await;

    let session_layer = Session::init(app_state.pool.clone()).await;

    let protected_routes = Router::new()
        .merge(todos_routes())
        .merge(books_routes()) // ✅ Authentication required.
        .route_layer(middleware::from_fn(required_authentication));

    let app = Router::new()
        .merge(auth_routes())
        // .merge(books_routes()) // ❌ 401 Unauthorized.
        .merge(protected_routes)
        .layer(middleware::from_fn(authenticate))
        // .merge(books_routes()) // ❌ Missing Extension (CurrentUser).
        .with_state(app_state)
        .layer(session_layer);

    let listener = tokio::net::TcpListener::bind(ADDR)
        .await
        .expect("Failed to bind addr");

    tracing::info!("Listening at {}", listener.local_addr().unwrap());

    axum::serve(listener, app)
        .await
        .expect("Failed to start the server");
}
