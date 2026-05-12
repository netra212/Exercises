use axum::Router;

mod app_state;
mod domain;
mod utils;

use crate::app_state::AppState;
use crate::domain::url::routes::url_routes;
use crate::utils::setup_tracing::setup_tracing;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub const PORT_8000: &str = "127.0.0.1:8000";

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    setup_tracing();

    let pool = AppState::create_db_pool()
        .await
        .expect("Failed to create database pool");

    let app_state = AppState { pool };

    let app = Router::new().merge(url_routes()).with_state(app_state);

    let listener = tokio::net::TcpListener::bind(PORT_8000).await.unwrap();

    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}
