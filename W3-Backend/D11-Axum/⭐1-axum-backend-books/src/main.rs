use axum::{Router, error_handling::HandleErrorLayer};
use std::time::Duration;
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;
use W3_D11_02_axum_backend_books::{constants, domain, utils};

use constants::others::PORT_8000;
use domain::book::routes::books_routes;
use utils::{
    db::DbArcRwLock, handle_timeout_error::handle_timeout_error, setup_tracing::setup_tracing,
};

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


#[tokio::main]
async fn main() {
    setup_tracing();

    let db = DbArcRwLock::default();

    let app = Router::new()
        .merge(books_routes())
        // Add middleware to all routes
        .layer(
            ServiceBuilder::new()
                .layer(HandleErrorLayer::new(handle_timeout_error))
                .timeout(Duration::from_secs(10))
                .layer(TraceLayer::new_for_http())
                .into_inner(),
        )
        .with_state(db);

    let listener = TcpListener::bind(PORT_8000).await.unwrap();

    println!("🚀 Listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}
