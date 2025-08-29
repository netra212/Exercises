#![recursion_limit = "256"]

use app::app::App;
use app::shell::shell;
use axum::Router;
use leptos::logging::log;
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, generate_route_list};

#[tokio::main]
async fn main() {
    // TODO: Get Leptos configuration using get_configuration(None)
    // TODO: Extract site_addr and leptos_options from configuration
    todo!();

    // TODO: Generate route list from App component using generate_route_list

    // TODO: Create Router with:
    // - .leptos_routes() passing leptos_options, routes, and shell function
    // - .fallback() for 404 errors using file_and_error_handler
    // - .with_state() passing leptos_options

    // TODO: Log the listening address
    // TODO: Create TcpListener bound to the address
    // TODO: Serve the app using axum::serve
}
