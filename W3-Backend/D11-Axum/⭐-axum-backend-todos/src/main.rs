use axum::Router;
use tokio::net::TcpListener;

mod app_state;
mod domain;

use crate::app_state::AppState;
use crate::domain::todo::routes::todo_routes;

const PORT_8000: &str = "127.0.0.1:8000";

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


#[tokio::main]
async fn main() {
    // 1. app
    let app_state = AppState::default();
    let app = Router::new().with_state(app_state);

    // 2. listener
    let listener = TcpListener::bind(PORT_8000).await.unwrap();
    println!("🚀 Listening on {}", listener.local_addr().unwrap());

    // 3. serve
    axum::serve(listener, app).await.unwrap();
}
